use std::{ffi::OsStr, path::Path};

pub fn open(path: impl AsRef<Path>) -> Result<(), opener::OpenError> {
    let path = path.as_ref();

    // TODO: do better in linux
    //     : currently it cannot even launch executables

    Ok(opener::open(path)?)
}

pub fn exec_detached<Arg: AsRef<OsStr>>(
    program: impl AsRef<OsStr>,
    args: impl IntoIterator<Item = Arg>,
    cwd: &Path,
) -> anyhow::Result<()> {
    let mut command = std::process::Command::new(program);
    command
        .args(args)
        .current_dir(cwd)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());

    #[cfg(unix)]
    {
        // TODO: won't it lead to zombie apocalypse? (zombie processes overflow)
        use std::os::unix::process::CommandExt as _;
        // TODO: command.setsid(true); when stable
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(
            windows_sys::Win32::System::Threading::CREATE_NO_WINDOW |
            windows_sys::Win32::System::Threading::DETACHED_PROCESS
        );
    }

    let _ = command.spawn()?;
    Ok(())
}
