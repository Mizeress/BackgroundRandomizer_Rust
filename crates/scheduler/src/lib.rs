use std::error::Error;
use std::path::Path;

pub fn update_schedule(target_exe: &Path, interval_minutes: u32) -> Result<(), Box<dyn Error>> {
    if interval_minutes == 0 {
        return Err("interval_minutes must be greater than 0".into());
    }

    if !target_exe.exists() {
        return Err(format!("Target executable not found: {}", target_exe.display()).into());
    }

    platform::update_schedule(target_exe, interval_minutes)
}

// --- Windows ---
#[cfg(target_os = "windows")]
mod platform {
    use std::error::Error;
    use std::path::Path;
    use std::process::Command;
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x08000000;

    pub fn update_schedule(target_exe: &Path, interval_minutes: u32) -> Result<(), Box<dyn Error>> {
        let exe_str = target_exe.to_str().ok_or("Target executable invalid")?;

        //Wrap the path in quotes to handle paths containing spaces
        let task_run = format!("\"{}\"", exe_str);
        let interval_str = interval_minutes.to_string();

        //Build and run the command to schedule the task
        let output = Command::new("schtasks")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "/Create",
                "/TN", //Task Name
                "RandomBg",
                "/TR", //Task Run
                &task_run,
                "/SC", //Schedule Type
                "MINUTE",
                "/MO", //Modifer (how often it runs in its type)
                &interval_str,
                "/IT", //Run interactively in the logged-on user's desktop session
                "/F", //Overwrite task if exists
            ])
            .output()?; //Executes the command and waits for it to return a Result<Output> with stdot and std err and status

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("schtasls failed: {}", stderr.trim()).into());
        }

        Ok(())
    }

    // --- Placeholder for macOS / Linux later ---
    #[cfg(not(target_os = "windows"))]
    mod platform {
        use std::error::Error;
        use std::path::Path;

        pub fn update_schedule(_target_exe: &Path, _interval_minutes: u32) -> Result<(), Box<dyn Error>> {
            Err("Scheduling is not yet implemented for this OS".into())
        }
    }
}