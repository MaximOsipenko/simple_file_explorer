use std::path::Path;

pub fn open(path: impl AsRef<Path>) -> Result<(), opener::OpenError> {
    let path = path.as_ref();

    // TODO: do better in linux
    //     : currently it cannot even launch executables

    Ok(opener::open(path)?)
}
