use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Git {
    /// Directory that holds the bare repositories, relative to the application directory or absolute.
    #[env("GIT_STORAGE_PATH", default = "storage/repositories")]
    pub storage_path: String,
}
