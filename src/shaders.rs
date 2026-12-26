//! Alle Shader. Farben sind linear und dürfen heller als 1 sein.

pub const VERTEX: &str = r#"#version 100
precision highp float;
attribute vec3 in_pos;
attribute vec3 in_normal;
attribute vec4 in_color;
attribute vec4 in_row0;
attribute vec4 in_row1;
attribute vec4 in_row2;
attribute vec4 in_tint;
attribute vec4 in_extra;
uniform mat4 view_proj;
uniform mat4 light_proj;
uniform vec4 bend;
varying vec3 v_world;
varying vec3 v_normal;
varying vec4 v_color;
varying vec4 v_extra;
varying vec3 v_shadow;
varying vec3 v_local;
varying float v_emit;
varying vec2 v_uv;
void main() {
    vec4 p = vec4(in_pos, 1.0);
    vec3 world = vec3(dot(in_row0, p), dot(in_row1, p), dot(in_row2, p));
    v_world = world;
    v_local = in_pos;
    v_normal = vec3(dot(in_row0.xyz, in_normal), dot(in_row1.xyz, in_normal), dot(in_row2.xyz, in_normal));
    v_uv = in_normal.xy;
    // Alpha der Farbe: 0 bis 1 Färbeanteil, ab 2 feste Leuchtfarbe, ab -1 gefärbte Leuchtfarbe.
    float share = clamp(in_color.a, 0.0, 1.0);
    v_emit = 0.0;
    if (in_color.a > 1.5) { share = 0.0; v_emit = in_color.a - 2.0; }
    if (in_color.a < -0.5) { share = 1.0; v_emit = -in_color.a - 1.0; }
    vec3 base = in_color.rgb * mix(vec3(1.0), in_tint.rgb, share);
    v_color = vec4(pow(max(base, vec3(0.0)), vec3(2.2)), in_tint.a);
    v_extra = in_extra;
    v_shadow = (light_proj * vec4(world, 1.0)).xyz;
    if (bend.z > 0.5) { world.y = -world.y; }
    if (in_extra.z < 3.5 || in_extra.z > 4.5) {
        float d = max(-world.z, 0.0);
        world.x += bend.x * d * d;
        world.y -= bend.y * d * d;
    }
    gl_Position = view_proj * vec4(world, 1.0);
}"#;

pub const FRAGMENT_HEAD: &str = r#"#version 100
precision highp float;
varying vec3 v_world;
varying vec3 v_normal;
varying vec4 v_color;
varying vec4 v_extra;
varying vec3 v_shadow;
varying vec3 v_local;
varying float v_emit;
varying vec2 v_uv;
uniform sampler2D shadow_map;
uniform sampler2D mirror_map;
uniform vec4 sun_dir;
uniform vec4 sun;
uniform vec4 sky;
uniform vec4 ground;
uniform vec4 fog;
uniform vec4 accent;
uniform vec4 accent2;
uniform vec4 misc;
uniform vec4 bend;
uniform vec4 eye;
uniform vec4 screen;
uniform vec4 light_pos[16];
uniform vec4 light_color[16];

float hash(vec2 p) {
    p = fract(p * vec2(0.1031, 0.1137));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float cloud(vec2 p) {
    return noise(p) * 0.55 + noise(p * 2.1 + 7.0) * 0.3 + noise(p * 4.3 + 3.0) * 0.15;
}
float depth_at(vec2 uv) {
    return dot(texture2D(shadow_map, uv), vec4(1.0, 1.0 / 255.0, 1.0 / 65025.0, 1.0 / 16581375.0));
}
float shadow() {
    if (sun_dir.w < 0.5) { return 1.0; }
    vec3 p = v_shadow * 0.5 + 0.5;
    if (p.x < 0.01 || p.x > 0.99 || p.y < 0.01 || p.y > 0.99 || p.z > 0.999) { return 1.0; }
    float sum = 0.0;
    for (int y = 0; y < 3; y++) {
        for (int x = 0; x < 3; x++) {
            vec2 offset = (vec2(float(x), float(y)) - 1.0) * (1.3 / 2048.0);
            sum += step(p.z - 0.0024, depth_at(p.xy + offset));
        }
    }
    float side = max(abs(p.x - 0.5), abs(p.y - 0.5)) * 2.0;
    return mix(sum / 9.0, 1.0, smoothstep(0.8, 0.98, side));
}
vec3 lamps(vec3 n, vec3 view, float gloss) {
    vec3 sum = vec3(0.0);
    for (int i = 0; i < 16; i++) {
        float reach = light_pos[i].w;
        if (reach > 0.0) {
            vec3 d = light_pos[i].xyz - v_world;
            float len = length(d);
            float a = max(0.0, 1.0 - len / reach);
            vec3 l = d / max(len, 0.001);
            float s = pow(max(dot(n, normalize(l + view)), 0.0), 40.0) * gloss;
            sum += light_color[i].rgb * a * a * (0.3 + 0.7 * max(dot(n, l), 0.0) + s);
        }
    }
    return sum;
}
"#;

/// Straße und Umgebung; jede Welt hat ihren eigenen Belag.
pub const FRAGMENT_GROUND: &str = r#"
const float HALF = 4.6;
float line(float x, float at, float width) {
    return smoothstep(width + 0.03, width, abs(x - at));
}
// rgb: Grundfarbe, a: Glätte. `glow` leuchtet selbst.
vec4 pave(vec2 q, out vec3 glow) {
    float ax = abs(q.x);
    float road = step(ax, HALF + 0.12);
    float grain = noise(q * 9.0) * 0.5 + noise(q * 23.0) * 0.5;
    float broad = cloud(q * 0.35);
    float puddle = smoothstep(0.42, 0.62, broad + 0.12 * grain) * bend.w;
    vec3 c = vec3(0.022, 0.024, 0.032) * (0.6 + 0.8 * grain);
    float gloss = mix(0.16, 0.95, puddle);
    glow = vec3(0.0);
    float area = screen.z;
    float beat = 0.75 + 0.25 * sin(misc.z * 2.2 - q.y * 0.35);
    if (area < 0.5) {
        float dash = step(fract(q.y / 5.0), 0.5);
        c += vec3(0.22, 0.23, 0.26) * line(ax, 1.53, 0.05) * dash * (0.5 + 0.5 * grain);
        glow += accent.rgb * line(ax, HALF, 0.035) * 3.2 * beat;
        if (road < 0.5) {
            vec2 tile = abs(fract(q * 0.8) - 0.5);
            c = vec3(0.035, 0.034, 0.045) * (0.7 + 0.5 * hash(floor(q * 0.8))) * (1.0 - 0.6 * smoothstep(0.46, 0.49, max(tile.x, tile.y)));
        }
    } else if (area < 1.5) {
        vec2 slab = vec2(q.x / 3.07 + 0.5, q.y / 4.0);
        vec2 edge = abs(fract(slab) - 0.5);
        float joint = smoothstep(0.485, 0.495, max(edge.x, edge.y));
        c = vec3(0.05, 0.055, 0.056) * (0.55 + 0.6 * grain) * (0.85 + 0.3 * hash(floor(slab)));
        c *= 1.0 - 0.7 * joint;
        float hazard = step(0.5, fract((q.x + q.y) * 0.9));
        c = mix(c, mix(vec3(0.01), vec3(0.42, 0.25, 0.02), hazard) * (0.5 + 0.5 * grain), line(ax, HALF - 0.05, 0.15));
        glow += accent.rgb * line(ax, HALF + 0.2, 0.03) * 1.6 * step(0.82, fract(q.y * 0.25)) * 2.0;
    } else if (area < 2.5) {
        float plank = floor(q.y * 1.7);
        float seam = smoothstep(0.44, 0.5, abs(fract(q.y * 1.7) - 0.5));
        float wood = noise(vec2(q.x * 1.2 + plank * 7.3, q.y * 16.0));
        c = mix(vec3(0.05, 0.022, 0.02), vec3(0.11, 0.05, 0.036), wood) * (0.65 + 0.6 * hash(vec2(plank, 3.0)));
        c *= 1.0 - 0.8 * seam;
        gloss *= 0.8;
        float bulb = length(vec2((ax - HALF) * 1.0, fract(q.y * 0.9) / 0.9 - 0.5));
        float turn = step(0.5, fract(floor(q.y * 0.9) * 0.5 + floor(misc.z * 3.0) * 0.5));
        glow += mix(accent.rgb, accent2.rgb, turn) * smoothstep(0.11, 0.04, bulb) * 5.0;
        if (road < 0.5) { c = vec3(0.03, 0.022, 0.03) * (0.5 + broad + 0.4 * grain); gloss = 0.3 * puddle; }
    } else {
        vec2 plate = vec2(q.x / 2.3, q.y / 2.3);
        vec2 edge = abs(fract(plate) - 0.5);
        c = vec3(0.045, 0.037, 0.036) * (0.5 + 0.6 * grain) * (0.75 + 0.5 * hash(floor(plate)));
        c *= 1.0 - 0.75 * smoothstep(0.478, 0.492, max(edge.x, edge.y));
        float rivet = length((abs(fract(plate) - 0.5) - 0.42) * 2.3);
        c += vec3(0.07, 0.05, 0.045) * smoothstep(0.075, 0.05, rivet);
        gloss = 0.3 + 0.25 * broad;
        float crack = abs(noise(q * 0.8) - noise(q * 0.9 + 17.0));
        float hot = smoothstep(0.022, 0.0, crack) * smoothstep(0.56, 0.72, cloud(q * 0.23 + 40.0));
        glow += vec3(2.2, 0.32, 0.03) * hot * beat;
        if (road < 0.5) {
            float flow = cloud(vec2(q.x * 0.5, q.y * 0.3) + vec2(misc.z * 0.1, misc.z * 0.22));
            float crust = smoothstep(0.34, 0.5, flow);
            float bank = smoothstep(HALF + 0.3, HALF + 1.3, ax);
            c = mix(vec3(0.03, 0.02, 0.02), vec3(0.015), bank);
            glow += mix(vec3(1.9, 0.27, 0.02), vec3(0.1, 0.008, 0.003), crust) * bank;
            gloss = 0.1;
        }
    }
    return vec4(c, gloss);
}
vec3 mirrored(vec2 uv, float blur) {
    vec3 sum = texture2D(mirror_map, uv).rgb * 0.28;
    sum += texture2D(mirror_map, uv + vec2(0.0, blur)).rgb * 0.2;
    sum += texture2D(mirror_map, uv - vec2(0.0, blur)).rgb * 0.2;
    sum += texture2D(mirror_map, uv + vec2(blur * 0.4, blur * 2.2)).rgb * 0.16;
    sum += texture2D(mirror_map, uv - vec2(blur * 0.4, blur * 2.2)).rgb * 0.16;
    return min(sum, vec3(6.0));
}
vec3 street(vec3 view) {
    vec2 q = vec2(v_world.x, misc.w - v_world.z);
    vec3 glow;
    vec4 m = pave(q, glow);
    float far = clamp(length(v_world.xz) / 60.0, 0.0, 1.0);
    vec2 r = vec2(noise(q * 5.0 + misc.z * 0.6), noise(q * 5.0 + 31.0 - misc.z * 0.5)) - 0.5;
    if (bend.w > 0.5) {
        // Ringe fallender Tropfen
        vec2 cell = floor(q * 1.6);
        float seed = hash(cell);
        float age = fract(misc.z * 0.9 + seed * 7.0);
        vec2 off = fract(q * 1.6) - 0.5 - (vec2(hash(cell + 3.0), hash(cell + 9.0)) - 0.5) * 0.4;
        float ring = smoothstep(0.05, 0.0, abs(length(off) - age * 0.34)) * (1.0 - age);
        r += normalize(off + 0.001) * ring * 1.2 * (1.0 - far);
    }
    vec3 n = normalize(vec3(r.x * 0.12, 1.0, r.y * 0.12) * vec3(1.0 - far, 1.0, 1.0 - far));
    float shade = shadow();
    vec3 light = sky.rgb + sun.rgb * max(dot(n, sun_dir.xyz), 0.0) * shade + lamps(n, view, 2.5 * m.a);
    vec3 color = m.rgb * light;
    float fresnel = 0.22 + 0.78 * pow(1.0 - max(dot(n, view), 0.0), 3.0);
    if (screen.w > 0.5) {
        vec2 uv = gl_FragCoord.xy * screen.xy + r * vec2(0.02, 0.045) * (0.3 + 0.7 * (1.0 - far)) * (1.1 - m.a * 0.7);
        color += mirrored(uv, 0.004 + 0.014 * (1.0 - m.a)) * m.a * fresnel * 0.85;
    } else {
        color += fog.rgb * m.a * fresnel;
    }
    // Reflex des Mondes
    color += sun.rgb * pow(max(dot(n, normalize(sun_dir.xyz + view)), 0.0), 120.0) * m.a * shade * 0.5;
    return color + glow;
}
"#;

pub const FRAGMENT_MAIN: &str = r#"
vec3 heaven(vec3 d) {
    float area = screen.z;
    float h = max(d.y, 0.0);
    vec3 top = fog.rgb * 0.16 + vec3(0.002, 0.003, 0.008);
    vec3 c = mix(fog.rgb * 1.25, top, smoothstep(0.0, 0.42, h));
    vec2 q = d.xz / (h + 0.13);
    float veil = cloud(q * 0.9 + vec2(misc.z * 0.012, 0.0));
    c += (accent.rgb * 0.05 + fog.rgb * 0.8) * smoothstep(0.45, 0.8, veil) * smoothstep(0.02, 0.2, h);
    vec2 g = d.xy / max(-d.z, 0.05) * 60.0;
    float star = step(0.988, hash(floor(g))) * smoothstep(0.4, 0.1, length(fract(g) - 0.5));
    c += vec3(0.8, 0.9, 1.2) * star * smoothstep(0.12, 0.4, h) * (1.0 - smoothstep(0.4, 0.6, veil)) * 1.4;
    // Mond mit Katzenohren aus Kratern und Hof
    vec3 m = normalize(vec3(-0.42, 0.34, -1.0));
    float a = distance(d, m);
    vec3 glow = area > 2.5 ? vec3(1.3, 0.32, 0.12) : (area > 1.5 ? vec3(1.2, 0.8, 0.5) : vec3(0.75, 0.9, 1.25));
    float disc = smoothstep(0.112, 0.106, a);
    float crater = cloud((d.xy - m.xy) * 26.0 + 5.0);
    c = mix(c, glow * (0.9 + 1.2 * crater), disc * (1.0 - 0.6 * smoothstep(0.5, 0.75, veil)));
    c += glow * (0.045 / (a * a * 9.0 + 0.12)) * 0.55;
    return c;
}
void main() {
    float material = v_extra.z;
    vec3 view = normalize(eye.xyz - v_world);
    if (bend.z > 0.5) {
        if (material < 3.5 || material > 4.5) {
            if (v_world.y < 0.015) { discard; }
        }
        view = normalize(vec3(eye.x, -eye.y, eye.z) - v_world);
    }
    vec3 albedo = v_color.rgb;
    float haze = smoothstep(misc.x, misc.y, -v_world.z);
    if (material > 2.5) {
        if (material < 3.5) {
            float d = clamp(1.0 - length(v_uv), 0.0, 1.0);
            gl_FragColor = vec4(albedo * v_extra.y * d * d * d * v_color.a * (1.0 - haze * 0.7), 1.0);
        } else if (material < 4.5) {
            vec3 dir = normalize(v_world);
            gl_FragColor = vec4(heaven(dir), 1.0);
        } else if (material < 5.5) {
            float core = mix(1.0, 0.55 + 0.45 * max(dot(normalize(v_normal), view), 0.0), 0.6);
            gl_FragColor = vec4(mix(albedo * v_extra.y * core, fog.rgb, haze * 0.75), 1.0);
        } else if (material < 6.5) {
            vec2 uv = v_uv;
            float scan = 0.72 + 0.28 * sin(uv.y * 46.0 - misc.z * 5.0);
            float side = max(smoothstep(0.86, 1.0, abs(uv.x)), smoothstep(0.86, 1.0, abs(uv.y)));
            float sweep = smoothstep(0.12, 0.0, abs(fract(misc.z * 0.35) * 2.6 - 1.3 - uv.y));
            float body = 0.2 + 0.16 * (1.0 - uv.y) * 0.5;
            float a = (body * scan + side * 0.9 + sweep * 0.2) * v_color.a;
            gl_FragColor = vec4(albedo * a * (1.0 + v_extra.w * 2.0) * (1.0 - haze * 0.5), 1.0);
        } else if (material < 7.5) {
            float puff = noise(v_uv * 2.3 + v_extra.w * 9.0) * 0.6 + 0.4;
            float d = clamp(1.0 - length(v_uv), 0.0, 1.0);
            vec3 light = sky.rgb * 1.4 + sun.rgb * 0.35 + lamps(vec3(0.0, 1.0, 0.0), view, 0.0) * 0.7;
            gl_FragColor = vec4(mix(albedo * light + albedo * v_extra.y, fog.rgb, haze), smoothstep(0.0, 0.55, d * puff) * v_color.a);
        } else if (material < 8.5) {
            // Warnfläche: gefüllt bis zum Einschlag
            vec2 uv = v_uv;
            float round = v_extra.x;
            float d = round > 0.5 ? length(uv) : abs(uv.x);
            if (d > 1.0) { discard; }
            float rim = smoothstep(0.9, 0.96, d);
            float fill = step(round > 0.5 ? d : abs(uv.x), v_extra.w);
            float stripe = step(0.5, fract((v_world.x + v_world.z) * 0.7 + misc.z * 1.5));
            float a = rim * 0.95 + fill * 0.34 + stripe * 0.12;
            gl_FragColor = vec4(albedo * (1.4 + rim * 2.0), a * v_color.a);
        } else if (material < 9.5) {
            vec3 n = normalize(v_normal);
            float edge = pow(1.0 - abs(dot(n, view)), 2.5);
            vec2 q = v_local.xz * 5.0 + v_local.y * 3.0;
            float cell = smoothstep(0.42, 0.5, max(abs(fract(q.x) - 0.5), abs(fract(q.y) - 0.5)));
            gl_FragColor = vec4(albedo * (edge * 1.3 + cell * 0.1 + 0.03) * v_color.a, 1.0);
        } else if (material < 10.5) {
            float a = max(1.0 - abs(v_uv.x), 0.0);
            float b = 1.0 - pow(abs(v_uv.y), 3.0);
            gl_FragColor = vec4(albedo * v_extra.y * a * a * b * v_color.a * (1.0 - haze * 0.7), 1.0);
        } else if (material < 11.5) {
            // Lichtkegel: oben hell, unten verlaufend
            float a = max(1.0 - abs(v_uv.x), 0.0);
            float b = v_uv.y * 0.5 + 0.5;
            float dust = 0.75 + 0.5 * noise(v_world.xy * 1.4 + misc.z * 0.3);
            gl_FragColor = vec4(albedo * v_extra.y * a * a * b * b * dust * v_color.a * (1.0 - haze), 1.0);
        } else {
            float d = length(v_uv);
            float a = smoothstep(0.62, 0.92, d) * smoothstep(1.0, 0.93, d);
            gl_FragColor = vec4(albedo * v_extra.y * a * v_color.a, 1.0);
        }
        return;
    }
    if (material > 0.5) {
        vec3 c = street(view);
        gl_FragColor = vec4(mix(c, fog.rgb, haze), 1.0);
        return;
    }
    float burn = 0.0;
    if (v_extra.x > 0.0) {
        float grain = noise(v_local.xy * 9.0 + v_local.z * 7.0) * 0.7 + noise(v_local.zy * 21.0) * 0.3;
        float cut = v_extra.x * 1.1;
        if (grain < cut) { discard; }
        burn = smoothstep(0.13, 0.0, grain - cut);
    }
    vec3 n = normalize(v_normal);
    if (dot(n, view) < -0.25) { n = -n; }
    float facing = dot(n, sun_dir.xyz);
    float lit = smoothstep(-0.2, 0.9, facing);
    lit *= mix(1.0, facing > -0.1 ? shadow() : 1.0, smoothstep(-0.1, 0.12, facing));
    vec3 light = mix(ground.rgb, sky.rgb, n.y * 0.5 + 0.5) + sun.rgb * lit + lamps(n, view, 0.7);
    vec3 color = albedo * light;
    // Gegenlicht hebt die Figuren vom dunklen Grund ab.
    float rim = pow(1.0 - max(dot(n, view), 0.0), 3.0);
    color += (accent.rgb * 0.16 + sun.rgb * 0.3) * rim * (0.35 + 0.65 * max(n.y, 0.0)) * (0.25 + albedo);
    color += albedo * (v_emit * 2.4 + v_extra.y);
    color = mix(color, vec3(2.2, 1.7, 1.4), clamp(v_extra.w, 0.0, 1.0) * 0.34);
    color += vec3(5.0, 1.5, 0.25) * burn;
    gl_FragColor = vec4(mix(color, fog.rgb, haze * (1.0 - min(v_emit * 0.18, 0.55))), 1.0);
}"#;

pub const SHADOW_VERTEX: &str = r#"#version 100
precision highp float;
attribute vec3 in_pos;
attribute vec3 in_normal;
attribute vec4 in_color;
attribute vec4 in_row0;
attribute vec4 in_row1;
attribute vec4 in_row2;
attribute vec4 in_tint;
attribute vec4 in_extra;
uniform mat4 light_proj;
varying float v_depth;
varying float v_drop;
void main() {
    vec4 p = vec4(in_pos, 1.0);
    vec3 world = vec3(dot(in_row0, p), dot(in_row1, p), dot(in_row2, p));
    gl_Position = light_proj * vec4(world, 1.0);
    v_depth = gl_Position.z * 0.5 + 0.5;
    v_drop = in_extra.x > 0.45 || in_extra.z > 0.5 ? 1.0 : 0.0;
}"#;

pub const SHADOW_FRAGMENT: &str = r#"#version 100
precision highp float;
varying float v_depth;
varying float v_drop;
void main() {
    if (v_drop > 0.5) { discard; }
    vec4 c = fract(clamp(v_depth, 0.0, 0.99999) * vec4(1.0, 255.0, 65025.0, 16581375.0));
    c -= c.yzww * vec4(1.0 / 255.0, 1.0 / 255.0, 1.0 / 255.0, 0.0);
    gl_FragColor = c;
}"#;

pub const POST_VERTEX: &str = r#"#version 100
precision highp float;
attribute vec2 in_pos;
varying vec2 uv;
void main() {
    uv = in_pos * 0.5 + 0.5;
    gl_Position = vec4(in_pos, 0.0, 1.0);
}"#;

pub const DOWN_FRAGMENT: &str = r#"#version 100
precision highp float;
varying vec2 uv;
uniform sampler2D source;
uniform vec4 texel;
uniform vec4 mood;
vec3 tap(float x, float y) {
    vec3 c = min(texture2D(source, uv + vec2(x, y) * texel.xy).rgb, vec3(24.0));
    if (texel.z > 0.5) {
        // Nur Helles überstrahlt; einzelne Lichtpunkte dürfen nicht flackern.
        float l = max(c.r, max(c.g, c.b));
        c *= max(l - 0.75, 0.0) / max(l, 0.001);
        c /= 1.0 + l * 0.12;
    }
    return c;
}
void main() {
    vec3 c = tap(0.0, 0.0) * 0.125;
    c += (tap(-1.0, -1.0) + tap(1.0, -1.0) + tap(-1.0, 1.0) + tap(1.0, 1.0)) * 0.125;
    c += (tap(-2.0, 0.0) + tap(2.0, 0.0) + tap(0.0, -2.0) + tap(0.0, 2.0)) * 0.0625;
    c += (tap(-2.0, -2.0) + tap(2.0, -2.0) + tap(-2.0, 2.0) + tap(2.0, 2.0)) * 0.03125;
    gl_FragColor = vec4(c, 1.0);
}"#;

pub const UP_FRAGMENT: &str = r#"#version 100
precision highp float;
varying vec2 uv;
uniform sampler2D source;
uniform vec4 texel;
uniform vec4 mood;
vec3 tap(float x, float y) { return texture2D(source, uv + vec2(x, y) * texel.xy).rgb; }
void main() {
    vec3 c = tap(0.0, 0.0) * 4.0;
    c += (tap(-1.0, 0.0) + tap(1.0, 0.0) + tap(0.0, -1.0) + tap(0.0, 1.0)) * 2.0;
    c += tap(-1.0, -1.0) + tap(1.0, -1.0) + tap(-1.0, 1.0) + tap(1.0, 1.0);
    gl_FragColor = vec4(c / 16.0 * 0.82, 1.0);
}"#;

pub const FINISH_FRAGMENT: &str = r#"#version 100
precision highp float;
varying vec2 uv;
uniform sampler2D source;
uniform sampler2D bloom;
uniform vec4 texel;
uniform vec4 mood;
float hash(vec2 p) {
    p = fract(p * vec2(0.1031, 0.1137));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}
vec3 film(vec3 x) {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), 0.0, 1.0);
}
void main() {
    vec2 c = uv - 0.5;
    float edge = dot(c, c);
    vec2 split = c * edge * (0.006 + mood.y * 0.03 + mood.z * 0.008);
    vec3 color = vec3(texture2D(source, uv + split).r, texture2D(source, uv).g, texture2D(source, uv - split).b);
    color += texture2D(bloom, uv).rgb * 0.34;
    color *= 1.25;
    color = mix(color, color * vec3(0.72, 1.18, 0.78) + vec3(0.0, 0.012, 0.004), mood.z * 0.55);
    color *= 1.0 - edge * 1.05;
    color += vec3(0.9, 0.02, 0.02) * smoothstep(0.12, 0.6, edge) * mood.y;
    color += vec3(1.0, 0.95, 0.85) * mood.w;
    color = pow(film(color), vec3(1.0 / 2.2));
    float grain = hash(gl_FragCoord.xy + fract(mood.x) * 211.0) - 0.5;
    gl_FragColor = vec4(color + grain * 0.022, 1.0);
}"#;
