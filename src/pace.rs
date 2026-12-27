//! Senkt die Auflösung der 3D-Szene, wenn die Grafikkarte nicht nachkommt, und hebt sie wieder an.
//! Schrift und Anzeigen zeichnet macroquad danach in voller Auflösung.

/// Anteil der vollen Auflösung je Stufe.
const STEPS: [f32; 4] = [1.0, 0.85, 0.72, 0.6];
/// Bilder je Bewertung, etwa eine Dreiviertelsekunde.
const WINDOW: usize = 45;
/// Ab dieser mittleren Bildzeit in ms ruckelt es; 60 Bilder je Sekunde brauchen 16,7.
const LATE: f32 = 19.0;
/// Darunter ist die Grafikkarte nicht der Grund für ein langsames Bild.
const BUSY: f32 = 9.0;
/// So lange darf die Karte nach einer Anhebung voraussichtlich brauchen.
const ROOM: f32 = 12.0;

pub struct Pace {
    step: usize,
    frames: usize,
    time: f32,
    gpu: f32,
    gpu_frames: usize,
    /// Ruhige Bewertungen in Folge und wie viele es vor einer Anhebung braucht.
    calm: usize,
    patience: usize,
    since_raise: usize,
}

impl Pace {
    pub fn new() -> Pace {
        Pace { step: 0, frames: 0, time: 0.0, gpu: 0.0, gpu_frames: 0, calm: 0, patience: 8, since_raise: usize::MAX }
    }

    pub fn scale(&self) -> f32 {
        STEPS[self.step]
    }

    /// Nimmt die Dauer eines Bildes und, falls schon bekannt, die Arbeitszeit der Grafikkarte in ms.
    pub fn frame(&mut self, time: f32, gpu: Option<f32>) {
        // Einzelne Hänger beim Laden oder Verschieben des Fensters zählen nicht.
        if time > 120.0 {
            return;
        }
        self.frames += 1;
        self.time += time;
        if let Some(gpu) = gpu {
            self.gpu += gpu;
            self.gpu_frames += 1;
        }
        if self.frames < WINDOW {
            return;
        }
        let time = self.time / self.frames as f32;
        let gpu = (self.gpu_frames > 0).then(|| self.gpu / self.gpu_frames as f32);
        (self.frames, self.time, self.gpu, self.gpu_frames) = (0, 0.0, 0.0, 0);
        self.since_raise = self.since_raise.saturating_add(1);
        if time > LATE {
            self.calm = 0;
            if gpu.is_none_or(|g| g > BUSY) && self.step + 1 < STEPS.len() {
                // War die letzte Anhebung zu viel, erst deutlich später wieder versuchen.
                if self.since_raise < 12 {
                    self.patience = (self.patience * 2).min(128);
                }
                self.step = (self.step + if time > 30.0 { 2 } else { 1 }).min(STEPS.len() - 1);
            }
            return;
        }
        self.calm += 1;
        if self.step > 0 && self.calm >= self.patience {
            let growth = (STEPS[self.step - 1] / STEPS[self.step]).powi(2);
            if gpu.is_none_or(|g| g * growth < ROOM) {
                self.step -= 1;
                self.calm = 0;
                self.since_raise = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Karte, die bei voller Auflösung `full` ms braucht, an einem Bildschirm mit 60 Hz.
    fn play(pace: &mut Pace, full: f32, seconds: f32) -> usize {
        let (mut spent, mut changes) = (0.0, 0);
        while spent < seconds * 1000.0 {
            let gpu = full * pace.scale().powi(2);
            let time = gpu.max(16.7);
            let before = pace.step;
            pace.frame(time, Some(gpu));
            changes += usize::from(pace.step != before);
            spent += time;
        }
        changes
    }

    #[test]
    fn lowers_until_fluent_and_recovers() {
        let mut pace = Pace::new();
        play(&mut pace, 10.0, 20.0);
        assert_eq!(pace.scale(), 1.0, "schnelle Karte bleibt scharf");
        play(&mut pace, 25.0, 6.0);
        assert!(25.0 * pace.scale().powi(2) < LATE);
        play(&mut pace, 9.0, 60.0);
        assert_eq!(pace.scale(), 1.0, "danach wieder scharf");
    }

    #[test]
    fn does_not_flicker_between_steps() {
        for full in [19.5, 22.0, 26.0, 40.0] {
            let changes = play(&mut Pace::new(), full, 300.0);
            assert!(changes <= 4, "{full} ms: {changes} Wechsel");
        }
    }

    #[test]
    fn slow_processor_or_single_hitch_keeps_resolution() {
        let mut pace = Pace::new();
        for i in 0..600 {
            pace.frame(if i % 50 == 0 { 400.0 } else { 16.7 }, Some(8.0));
        }
        assert_eq!(pace.scale(), 1.0);
        for _ in 0..600 {
            pace.frame(28.0, Some(4.0));
        }
        assert_eq!(pace.scale(), 1.0);
    }
}
