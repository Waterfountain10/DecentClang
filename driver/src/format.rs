// driver/src/format.rs
use colored::Colorize;

use crate::cli::ColorWhen;

pub struct Paint {
    enabled: bool,
}

impl Paint {
    pub fn new(when: ColorWhen) -> Self {
        let enabled = match when {
            ColorWhen::Always => true,
            ColorWhen::Never => false,
            ColorWhen::Auto => atty::is(atty::Stream::Stdout),
        };
        if !enabled {
            colored::control::set_override(false);
        } else {
            colored::control::set_override(true);
        }
        Self { enabled }
    }

    pub fn hdr(&self, s: &str) -> String {
        if self.enabled {
            s.truecolor(212, 175, 55).bold().to_string()
        } else {
            s.to_string()
        }
    }

    pub fn flag(&self, s: &str) -> String {
        if self.enabled {
            s.bold().to_string()
        } else {
            s.to_string()
        }
    }

    pub fn cmd(&self, s: &str) -> String {
        if self.enabled {
            s.green().bold().to_string()
        } else {
            s.to_string()
        }
    }

    pub fn dim(&self, s: &str) -> String {
        if self.enabled {
            s.dimmed().to_string()
        } else {
            s.to_string()
        }
    }

    pub fn ok(&self, s: &str) -> String {
        if self.enabled {
            s.green().to_string()
        } else {
            s.to_string()
        }
    }

    pub fn err(&self, s: &str) -> String {
        if self.enabled {
            s.red().bold().to_string()
        } else {
            s.to_string()
        }
    }

    pub fn note(&self, s: &str) -> String {
        if self.enabled {
            s.blue().bold().to_string()
        } else {
            s.to_string()
        }
    }

    pub fn caret(&self, s: &str) -> String {
        if self.enabled {
            s.red().to_string()
        } else {
            s.to_string()
        }
    }
}

pub struct Table {
    col_width: usize,
    buf: String,
}

impl Table {
    pub fn new(col_width: usize) -> Self {
        Self {
            col_width,
            buf: String::new(),
        }
    }

    pub fn row(&mut self, left: String, right: &str) {
        self.buf.push_str(&format!(
            "  {:<width$} {}\n",
            left,
            right,
            width = self.col_width
        ));
    }
}

impl std::fmt::Display for Table {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.buf)
    }
}
