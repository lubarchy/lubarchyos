use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::WmError;
use crate::widgets::atomic_write;

/// Color palette tokens shared across Hyprland Lua, Quickshell, Ghostty, Fuzzel, Mako, and GTK.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeColors {
    pub background: String,
    pub surface: String,
    pub foreground: String,
    pub muted: String,
    #[serde(default = "default_selection")]
    pub selection: String,
    pub accent: String,
    #[serde(default)]
    pub accent_alt: Option<String>,
    #[serde(default = "default_red")]
    pub red: String,
    #[serde(default)]
    pub green: Option<String>,
    #[serde(default)]
    pub yellow: Option<String>,
    #[serde(default)]
    pub blue: Option<String>,
    #[serde(default)]
    pub magenta: Option<String>,
    #[serde(default)]
    pub cyan: Option<String>,
}

fn default_selection() -> String {
    "#334155".to_owned()
}

fn default_red() -> String {
    "#f87171".to_owned()
}

/// Complete theme definition stored in `theme.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeSpec {
    pub name: String,
    #[serde(default = "default_mode")]
    pub mode: String,
    pub colors: ThemeColors,
}

fn default_mode() -> String {
    "dark".to_owned()
}

/// Manages single-source-of-truth Lubarchy themes for Hyprland 0.57 Lua and Quickshell.
#[derive(Debug, Clone)]
pub struct ThemeManager {
    system_dir: PathBuf,
    user_dir: PathBuf,
}

impl ThemeManager {
    pub fn from_env() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_owned());
        Self {
            system_dir: PathBuf::from("/usr/share/lubarchy/themes"),
            user_dir: PathBuf::from(home).join(".config/lubarchy/themes"),
        }
    }

    pub fn new(system_dir: impl Into<PathBuf>, user_dir: impl Into<PathBuf>) -> Self {
        Self {
            system_dir: system_dir.into(),
            user_dir: user_dir.into(),
        }
    }

    pub fn active_dir(&self) -> PathBuf {
        self.user_dir.join("active")
    }

    pub fn active_name(&self) -> String {
        let path = self.active_dir().join("theme.name");
        fs::read_to_string(path)
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "midnight".to_owned())
    }

    pub fn list(&self) -> Result<Vec<String>, WmError> {
        let mut names = BTreeSet::new();
        for dir in [&self.system_dir, &self.user_dir] {
            if !dir.is_dir() {
                continue;
            }
            let rd = fs::read_dir(dir).map_err(|source| WmError::Io {
                path: dir.display().to_string(),
                source,
            })?;
            for item in rd {
                let entry = item.map_err(|source| WmError::Io {
                    path: dir.display().to_string(),
                    source,
                })?;
                let name = entry.file_name().to_string_lossy().to_string();
                if name == "active" {
                    continue;
                }
                if entry.path().join("theme.json").is_file() {
                    names.insert(name);
                }
            }
        }
        Ok(names.into_iter().collect())
    }

    fn resolve_theme_dir(&self, name: &str) -> Result<PathBuf, WmError> {
        if name.is_empty()
            || name == "active"
            || name.contains("..")
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err(WmError::InvalidId(name.to_owned()));
        }
        let user_candidate = self.user_dir.join(name);
        if user_candidate.join("theme.json").is_file() {
            return Ok(user_candidate);
        }
        let sys_candidate = self.system_dir.join(name);
        if sys_candidate.join("theme.json").is_file() {
            return Ok(sys_candidate);
        }
        Err(WmError::ThemeNotFound(name.to_owned()))
    }

    /// Generates active theme files for Hyprland 0.57 Lua, Quickshell, Ghostty, Fuzzel, Mako, and GTK.
    pub fn apply(&self, name: &str) -> Result<ThemeSpec, WmError> {
        let src_dir = self.resolve_theme_dir(name)?;
        let theme_json_path = src_dir.join("theme.json");
        let raw = fs::read_to_string(&theme_json_path).map_err(|source| WmError::Io {
            path: theme_json_path.display().to_string(),
            source,
        })?;
        let spec: ThemeSpec = serde_json::from_str(&raw)?;
        let active = self.active_dir();
        fs::create_dir_all(&active).map_err(|source| WmError::Io {
            path: active.display().to_string(),
            source,
        })?;

        atomic_write(&active.join("theme.json"), &raw)?;
        atomic_write(&active.join("theme.name"), &format!("{}\n", spec.name))?;

        let colors_toml = src_dir.join("colors.toml");
        if colors_toml.is_file() {
            let toml_raw = fs::read_to_string(&colors_toml).map_err(|source| WmError::Io {
                path: colors_toml.display().to_string(),
                source,
            })?;
            atomic_write(&active.join("colors.toml"), &toml_raw)?;
        }

        render_targets(&active, &spec)?;
        Ok(spec)
    }
}

fn hex_bare(color: &str) -> &str {
    color.trim().trim_start_matches('#')
}

fn render_targets(active: &Path, t: &ThemeSpec) -> Result<(), WmError> {
    let c = &t.colors;
    let accent_alt = c.accent_alt.as_deref().unwrap_or(&c.accent);

    // 1. Hyprland 0.57 native Lua snippet
    let hypr_lua = format!(
        "-- Generated by lubarchy-wm ({name})\n\
         hl.config({{\n\
           general = {{\n\
             col = {{\n\
               active_border = \"rgba({accent}ee)\",\n\
               inactive_border = \"rgba({muted}aa)\",\n\
             }},\n\
           }},\n\
           group = {{\n\
             col = {{\n\
               border_active = \"rgba({accent}ee)\",\n\
               border_inactive = \"rgba({muted}aa)\",\n\
             }},\n\
           }},\n\
         }})\n",
        name = t.name,
        accent = hex_bare(&c.accent),
        muted = hex_bare(&c.muted),
    );
    atomic_write(&active.join("hyprland.lua"), &hypr_lua)?;

    // 2. Ghostty
    let ghostty = format!(
        "# Generated by lubarchy-wm ({name})\n\
         background = {bg}\n\
         foreground = {fg}\n\
         cursor-color = {accent}\n\
         selection-background = {sel}\n\
         selection-foreground = {fg}\n",
        name = t.name,
        bg = c.background,
        fg = c.foreground,
        accent = c.accent,
        sel = c.selection,
    );
    atomic_write(&active.join("ghostty.conf"), &ghostty)?;

    // 3. Fuzzel
    let fuzzel = format!(
        "# Generated by lubarchy-wm ({name})\n\
         [colors]\n\
         background={bg}ee\n\
         text={fg}ff\n\
         match={accent}ff\n\
         selection={surface}ff\n\
         selection-text={fg}ff\n\
         selection-match={accent_alt}ff\n\
         border={accent}ff\n",
        name = t.name,
        bg = hex_bare(&c.background),
        fg = hex_bare(&c.foreground),
        accent = hex_bare(&c.accent),
        surface = hex_bare(&c.surface),
        accent_alt = hex_bare(accent_alt),
    );
    atomic_write(&active.join("fuzzel.ini"), &fuzzel)?;

    // 4. Mako
    let mako = format!(
        "# Generated by lubarchy-wm ({name})\n\
         background-color={bg}ee\n\
         text-color={fg}\n\
         border-color={accent}\n\
         progress-color=over {surface}\n",
        name = t.name,
        bg = c.background,
        fg = c.foreground,
        accent = c.accent,
        surface = c.surface,
    );
    atomic_write(&active.join("mako.conf"), &mako)?;

    // 5. GTK CSS
    let gtk_css = format!(
        "/* Generated by lubarchy-wm ({name}) */\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color {fg};\n\
         @define-color view_bg_color {surface};\n\
         @define-color view_fg_color {fg};\n\
         @define-color accent_color {accent};\n\
         @define-color accent_bg_color {accent};\n\
         @define-color accent_fg_color {bg};\n\
         @define-color destructive_color {red};\n",
        name = t.name,
        bg = c.background,
        fg = c.foreground,
        surface = c.surface,
        accent = c.accent,
        red = c.red,
    );
    atomic_write(&active.join("gtk.css"), &gtk_css)?;

    Ok(())
}
