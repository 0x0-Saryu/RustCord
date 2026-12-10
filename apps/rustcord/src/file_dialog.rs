//! Native file dialogs (desktop via `rfd`; stub on Android until a SAF picker
//! is wired up).

#[cfg(not(target_os = "android"))]
pub use rfd::FileDialog;

#[cfg(target_os = "android")]
pub struct FileDialog;

#[cfg(target_os = "android")]
impl FileDialog {
    pub fn new() -> Self {
        Self
    }

    pub fn set_title(self, _title: impl AsRef<str>) -> Self {
        self
    }

    pub fn add_filter(self, _name: impl AsRef<str>, _extensions: &[impl AsRef<str>]) -> Self {
        self
    }

    pub fn set_file_name(self, _file_name: impl AsRef<str>) -> Self {
        self
    }

    pub fn pick_file(self) -> Option<std::path::PathBuf> {
        None
    }

    pub fn pick_files(self) -> Option<Vec<std::path::PathBuf>> {
        None
    }

    pub fn save_file(self) -> Option<std::path::PathBuf> {
        None
    }
}
