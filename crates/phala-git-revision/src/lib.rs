#![no_std]

pub fn git_revision() -> &'static str {
    env!("NEXIS_GIT_REVISION")
}
