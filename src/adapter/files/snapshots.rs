//! The pictures a team has agreed on, in `snapshots/<system>/<check>/<shot>.png`, and are the new ones the same?
//! One set for each system: letters look different on Linux and on a Mac.

use std::{env::consts::OS, fs, path::Path};

use anyhow::{Context, Result};

use super::{SNAPSHOTS, own_folder, picture};
use crate::domain::{
    compare::{Compared, compare},
    report::{Outcome, Pair},
    suite::file_name,
};

/// Compares every shot of the checks. With `accept` the new ones become the agreed ones instead.
pub fn check(folder: &Path, outcomes: &mut [Outcome], percent: f64, accept: bool) -> Result<()> {
    let agreed = own_folder(folder, SNAPSHOTS)?.join(OS);
    // Loops, not maps: each step reads or writes a file and may fail.
    for outcome in outcomes {
        let of_check = agreed.join(file_name(&outcome.name)?);
        for shot in &outcome.shots {
            let file = of_check.join(format!("{}.png", shot.name));
            if accept {
                fs::create_dir_all(&of_check)?;
                fs::write(&file, &shot.png)
                    .with_context(|| format!("could not write {}", file.display()))?;
                outcome.notes.push(format!("accepted {}", file.display()));
                continue;
            }
            if !file.is_file() {
                outcome.notes.push(format!(
                    "{}: nothing to compare with on {OS}; look at the picture, then run with --accept",
                    shot.name
                ));
                continue;
            }
            let before = fs::read(&file)?;
            let old = picture::read(&before)
                .with_context(|| format!("{} is no picture", file.display()))?;
            let marked = match compare(&old, &picture::read(&shot.png)?) {
                Compared::Size([old, new]) => {
                    outcome.problems.push(format!(
                        "picture {}: it was {}x{}, and is {}x{}",
                        shot.name, old.0, old.1, new.0, new.1
                    ));
                    None
                }
                Compared::Points(found, _) if found <= percent => continue,
                Compared::Points(found, marked) => {
                    outcome.problems.push(format!(
                        "picture {}: {found:.2} % of it looks different; if it is meant so, run with --accept",
                        shot.name
                    ));
                    Some(picture::write(&marked)?)
                }
            };
            outcome
                .changed
                .insert(shot.name.clone(), Pair { before, marked });
        }
    }
    Ok(())
}
