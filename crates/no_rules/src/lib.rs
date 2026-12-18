pub mod cd_cs;
pub mod cd_mkdir;
pub mod cd_parent;
pub mod dry;
pub mod fix_alt_space;
pub mod git;
pub mod has_exists_script;
pub mod ls_lah;
pub mod man_no_space;
pub mod mkdir_p;
pub mod python_command;
pub mod python_execute;
pub mod registry;
pub mod remove_trailing_cedilla;
pub mod rm_dir;
pub mod sl_ls;
pub mod sudo;
pub mod support;
pub mod touch;

#[cfg(test)]
mod test_support;

pub use registry::rules;
