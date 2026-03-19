use std::path::Path;

pub fn open(path: impl AsRef<Path>) -> Result<(), opener::OpenError> {
    let path = path.as_ref();

    #[cfg(target_os = "linux")]
    {
        // Opener doesn't work well for most linux distros, so try gio first
        match gio_open(path) {
            Ok(()) => return Ok(()),
            Err(err) => {
                println!("try_gio_open failed: {}", err);
                // Fall back to the opener's xdg-open, better then nothing I guess
            },
        }
    }

    opener::open(path)?;
    Ok(())
}

#[cfg(target_os = "linux")]
fn gio_open(path: &Path) -> Result<(), gio::glib::Error> {
    use gio::prelude::AppInfoExt as _;

    let path = path.canonicalize().map_err(|err| gio::glib::Error::new(
        gio::glib::FileError::Io,
        &err.to_string()
    ))?;

    let file = gio::File::for_path(path);
    let Some(app_info) = gio_choose_app(&file)? else {
        // cancelled
        return Ok(());
    };

    let context = gio::AppLaunchContext::new();
    app_info.launch(&[file], Some(&context))
}

#[cfg(target_os = "linux")]
fn gio_choose_app(file: &gio::File) -> Result<Option<gio::AppInfo>, gio::glib::Error> {
    use gio::prelude::FileExt as _;

    let content_type = file.query_info(
        "standard::content-type", 
        gio::FileQueryInfoFlags::NONE, 
        gio::Cancellable::NONE
    )?.content_type().ok_or_else(|| gio::glib::Error::new(
        gio::glib::FileError::Failed, 
        "Could not determine content type"
    ))?;

    if content_type.starts_with("application/") {
        todo!("launch app as an app")
    }

    let recommended = gio::AppInfo::recommended_for_type(&content_type);
    let best_match = recommended.into_iter().next();
    if let Some(best_match) = best_match {
        return Ok(Some(best_match));
    }

    // probably should do something completely different but who knows
    todo!("display egui dialog for app selector??")
}

// TODO: remove me
#[test]
fn test_gio_open() {
    gio_open("/home/mosi/mine/code/rust/file_explorer/src/file_opener.rs".as_ref()).unwrap();
}
