//! Starter animation (Phase 12, COMPLIANCE-REVIEW: CR-03): a storyboard of short scenes played in
//! the browser (browser speech synthesis, no voice provider). Optional material kind - only when
//! the teacher chooses it and the multimedia flag is on.

use serde::{Deserialize, Serialize};

/// One scene.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnimationScene {
    /// Duration in seconds.
    pub seconds: u16,
    /// What the narrator says.
    pub narration: String,
    /// What is shown (description for the teacher / for drawing).
    #[serde(default)]
    pub visual: String,
    /// Short text on screen.
    #[serde(default)]
    pub on_screen_text: String,
}

/// Storyboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Animation {
    /// Title.
    pub title: String,
    /// Scenes in order.
    pub scenes: Vec<AnimationScene>,
}

/// Phase 20 (the pilot teacher's test: "Animacja nie generuje się"): the model's timing rarely meets the
/// limits below exactly, and the grammar cannot express them (only the number of scenes), so three
/// rejected answers failed the job. What can be repaired is repaired instead: scene lengths are
/// held to 2-40 s and the total is scaled into 30-180 s, more than 12 scenes are cut, and an empty
/// narration takes the on-screen text or the visual. Fewer than 6 scenes stays an error.
pub fn fit(a: &mut Animation) {
    a.scenes.truncate(12);
    for s in &mut a.scenes {
        if s.narration.trim().is_empty() {
            s.narration = if s.on_screen_text.trim().is_empty() {
                s.visual.clone()
            } else {
                s.on_screen_text.clone()
            };
        }
        s.seconds = s.seconds.clamp(2, 40);
    }
    let total: u32 = a.scenes.iter().map(|s| u32::from(s.seconds)).sum();
    if total == 0 {
        return;
    }
    let target = total.clamp(30, 180);
    if target != total {
        for s in &mut a.scenes {
            let scaled = (u32::from(s.seconds) * target + total / 2) / total;
            s.seconds = u16::try_from(scaled).unwrap_or(40).clamp(2, 40);
        }
    }
}

/// Limits: 6-12 scenes, 2-40 seconds each, 30-180 seconds in total.
pub fn check(a: &Animation) -> Result<(), String> {
    let total: u32 = a.scenes.iter().map(|s| u32::from(s.seconds)).sum();
    if !(6..=12).contains(&a.scenes.len()) {
        return Err(format!("{} scenes (6-12 allowed)", a.scenes.len()));
    }
    if a.scenes
        .iter()
        .any(|s| !(2..=40).contains(&s.seconds) || s.narration.trim().is_empty())
    {
        return Err("scene length 2-40 s and narration required".into());
    }
    if !(30..=180).contains(&total) {
        return Err(format!("{total} s in total (30-180 allowed)"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anim(secs: &[u16], narration: &str) -> Animation {
        Animation {
            title: "t".into(),
            scenes: secs
                .iter()
                .map(|&seconds| AnimationScene {
                    seconds,
                    narration: narration.into(),
                    visual: "obraz".into(),
                    on_screen_text: String::new(),
                })
                .collect(),
        }
    }

    #[test]
    fn test_a_near_miss_is_repaired_and_then_passes() {
        // Too short in total (6 x 3 s = 18 s), one scene too long, empty narration.
        for mut a in [
            anim(&[3, 3, 3, 3, 3, 3], "głos"),
            anim(&[60, 50, 45, 45, 40, 40], ""),
            anim(&[1; 14], "g"),
        ] {
            assert!(check(&a).is_err());
            fit(&mut a);
            assert_eq!(
                check(&a),
                Ok(()),
                "{:?}",
                a.scenes.iter().map(|s| s.seconds).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn test_too_few_scenes_stay_an_error() {
        let mut a = anim(&[10, 10, 10], "g");
        fit(&mut a);
        assert!(check(&a).is_err());
    }
}
