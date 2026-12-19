use crate::theme::ColorTheme;
use serde::{Deserialize, Serialize};

pub const VIEWER_PRESET_LIST: &[&str] = &[
    "feh",
    "imv",
    "gio",
    "gnome-open",
    "gvfs-open",
    "xdg-open",
    "kde-open",
    "firefox",
];

pub const DICT_PRESET_LIST: &[&str] = &["dict", "sdcv", "wkdict"];

pub const TTS_PRESET_LIST: &[&str] = &["purr", "edge-tts", "trans"];
pub const DEFAULT_KOSYNC_SERVER: &str = "https://sync.koreader.rocks";

/// Text width used when the `width` setting is absent: for new books and
/// for the `=` width reset.
pub const DEFAULT_TEXT_WIDTH: usize = 80;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpdsCatalogConfig {
    pub name: String,
    pub url: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl Default for OpdsCatalogConfig {
    fn default() -> Self {
        Self {
            name: "Project Gutenberg".into(),
            url: "https://www.gutenberg.org/ebooks/search.opds/".into(),
            username: None,
            password: None,
        }
    }
}

/// Inline image policy for the reading view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum InlineImages {
    /// Keep the one-line `[Image: …]` placeholder (default).
    #[default]
    Placeholder,
    /// Reserve space in the text and render the image in the terminal when
    /// its block is fully visible.
    Shown,
}

impl InlineImages {
    pub fn label(self) -> &'static str {
        match self {
            InlineImages::Placeholder => "placeholder",
            InlineImages::Shown => "shown",
        }
    }

    pub fn next(self) -> Self {
        match self {
            InlineImages::Placeholder => InlineImages::Shown,
            InlineImages::Shown => InlineImages::Placeholder,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ParagraphStyle {
    #[default]
    Spaced,
    Compact,
    Indented,
}

impl ParagraphStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Spaced => "spaced",
            Self::Compact => "compact",
            Self::Indented => "indented",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Spaced => Self::Compact,
            Self::Compact => Self::Indented,
            Self::Indented => Self::Spaced,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum LineSpacing {
    #[default]
    Single,
    OneAndHalf,
    Double,
}

impl LineSpacing {
    pub fn label(self) -> &'static str {
        match self {
            Self::Single => "1.0",
            Self::OneAndHalf => "1.5",
            Self::Double => "2.0",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Single => Self::OneAndHalf,
            Self::OneAndHalf => Self::Double,
            Self::Double => Self::Single,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub default_viewer: String,
    pub dictionary_client: String,
    pub show_progress_indicator: bool,
    pub page_scroll_animation: bool,
    pub mouse_support: bool,
    pub color_theme: ColorTheme,
    pub seamless_between_chapters: bool,
    pub preferred_tts_engine: Option<String>,
    pub tts_engine_args: Vec<String>,
    pub width: Option<usize>,
    pub show_line_numbers: bool,
    pub show_top_bar: bool,
    pub show_reading_timer: bool,
    /// Directories scanned for ebooks by the library window (`~` expands to
    /// the home directory). A Calibre library root works as-is.
    pub library_directories: Vec<String>,
    /// Named OPDS catalogs. Credentials are kept in the mode-0600 config file.
    pub opds_catalogs: Vec<OpdsCatalogConfig>,
    /// Download destination. `None` selects Downloads/repy, with an app-data fallback.
    pub opds_download_directory: Option<String>,
    /// After an OPDS download, also add the book to the user's Calibre
    /// library via `calibredb add` (never touching Calibre's database
    /// directly). calibredb skips duplicates by default.
    pub opds_add_to_calibre: bool,
    /// Whether images render inline in the reading view or stay as one-line
    /// placeholders.
    pub inline_images: InlineImages,
    /// Spacing/indent treatment for ordinary prose paragraphs.
    pub paragraph_style: ParagraphStyle,
    /// Vertical spacing between wrapped prose lines.
    pub line_spacing: LineSpacing,
    /// Expand eligible prose lines to the configured text width.
    pub justify_text: bool,
    /// Pull KOReader progress automatically whenever a book is opened.
    pub kosync_auto_pull: bool,
    /// KOReader-compatible progress sync credentials.
    pub kosync_server: Option<String>,
    pub kosync_username: Option<String>,
    pub kosync_password: Option<String>,
}

impl Settings {
    pub fn merge(&mut self, other: Self) {
        self.default_viewer = other.default_viewer;
        self.dictionary_client = other.dictionary_client;
        self.show_progress_indicator = other.show_progress_indicator;
        self.page_scroll_animation = other.page_scroll_animation;
        self.mouse_support = other.mouse_support;
        self.color_theme = other.color_theme;
        self.seamless_between_chapters = other.seamless_between_chapters;
        if other.preferred_tts_engine.is_some() {
            self.preferred_tts_engine = other.preferred_tts_engine;
        }
        if !other.tts_engine_args.is_empty() {
            self.tts_engine_args = other.tts_engine_args;
        }
        self.width = other.width;
        self.show_line_numbers = other.show_line_numbers;
        self.show_top_bar = other.show_top_bar;
        self.show_reading_timer = other.show_reading_timer;
        if !other.library_directories.is_empty() {
            self.library_directories = other.library_directories;
        }
        if !other.opds_catalogs.is_empty() {
            self.opds_catalogs = other.opds_catalogs;
        }
        self.opds_download_directory = other.opds_download_directory;
        self.opds_add_to_calibre = other.opds_add_to_calibre;
        self.inline_images = other.inline_images;
        self.paragraph_style = other.paragraph_style;
        self.line_spacing = other.line_spacing;
        self.justify_text = other.justify_text;
        self.kosync_auto_pull = other.kosync_auto_pull;
        self.kosync_server = other.kosync_server;
        self.kosync_username = other.kosync_username;
        self.kosync_password = other.kosync_password;
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_viewer: "auto".to_string(),
            dictionary_client: "auto".to_string(),
            show_progress_indicator: true,
            page_scroll_animation: true,
            mouse_support: false,
            color_theme: ColorTheme::Default,
            seamless_between_chapters: false,
            preferred_tts_engine: Some("purr".to_string()),
            tts_engine_args: Vec::new(),
            width: None,
            show_line_numbers: false,
            show_top_bar: true,
            show_reading_timer: true,
            library_directories: Vec::new(),
            opds_catalogs: vec![OpdsCatalogConfig::default()],
            opds_download_directory: None,
            opds_add_to_calibre: false,
            inline_images: InlineImages::default(),
            paragraph_style: ParagraphStyle::default(),
            line_spacing: LineSpacing::default(),
            justify_text: false,
            kosync_auto_pull: true,
            kosync_server: Some(DEFAULT_KOSYNC_SERVER.to_string()),
            kosync_username: None,
            kosync_password: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CfgDefaultKeymaps {
    pub scroll_up: String,
    pub scroll_down: String,
    pub page_up: String,
    pub page_down: String,
    pub next_chapter: String,
    pub prev_chapter: String,
    pub beginning_of_ch: String,
    pub end_of_ch: String,
    pub shrink: String,
    pub enlarge: String,
    pub set_width: String,
    pub metadata: String,
    pub define_word: String,
    pub table_of_contents: String,
    pub follow: String,
    pub open_image: String,
    pub regex_search: String,
    pub show_hide_progress: String,
    pub mark_position: String,
    pub jump_to_position: String,
    pub add_bookmark: String,
    pub show_bookmarks: String,
    pub add_highlight: String,
    pub add_highlight_comment: String,
    pub show_highlights: String,
    pub quit: String,
    pub help: String,
    pub switch_color: String,
    pub tts_toggle: String,
    pub library: String,
}

impl Default for CfgDefaultKeymaps {
    fn default() -> Self {
        Self {
            scroll_up: "k".to_string(),
            scroll_down: "j".to_string(),
            page_up: "h".to_string(),
            page_down: "l".to_string(),
            next_chapter: "L".to_string(),
            prev_chapter: "H".to_string(),
            beginning_of_ch: "g".to_string(),
            end_of_ch: "G".to_string(),
            shrink: "-".to_string(),
            enlarge: "+".to_string(),
            set_width: "=".to_string(),
            metadata: "M".to_string(),
            define_word: "d".to_string(),
            table_of_contents: "t".to_string(),
            follow: "f".to_string(),
            open_image: "o".to_string(),
            regex_search: "/".to_string(),
            show_hide_progress: "s".to_string(),
            mark_position: "m".to_string(),
            jump_to_position: "`".to_string(),
            add_bookmark: "b".to_string(),
            show_bookmarks: "B".to_string(),
            add_highlight: "a".to_string(),
            add_highlight_comment: "c".to_string(),
            show_highlights: "A".to_string(),
            quit: "q".to_string(),
            help: "?".to_string(),
            switch_color: "c".to_string(),
            tts_toggle: "!".to_string(),
            library: "r".to_string(),
        }
    }
}

impl CfgDefaultKeymaps {
    pub fn merge(&mut self, other: Self) {
        self.scroll_up = other.scroll_up;
        self.scroll_down = other.scroll_down;
        self.page_up = other.page_up;
        self.page_down = other.page_down;
        self.next_chapter = other.next_chapter;
        self.prev_chapter = other.prev_chapter;
        self.beginning_of_ch = other.beginning_of_ch;
        self.end_of_ch = other.end_of_ch;
        self.shrink = other.shrink;
        self.enlarge = other.enlarge;
        self.set_width = other.set_width;
        self.metadata = other.metadata;
        self.define_word = other.define_word;
        self.table_of_contents = other.table_of_contents;
        self.follow = other.follow;
        self.open_image = other.open_image;
        self.regex_search = other.regex_search;
        self.show_hide_progress = other.show_hide_progress;
        self.mark_position = other.mark_position;
        self.jump_to_position = other.jump_to_position;
        self.add_bookmark = other.add_bookmark;
        self.show_bookmarks = other.show_bookmarks;
        self.add_highlight = other.add_highlight;
        self.add_highlight_comment = other.add_highlight_comment;
        self.show_highlights = other.show_highlights;
        self.quit = other.quit;
        self.help = other.help;
        self.switch_color = other.switch_color;
        self.tts_toggle = other.tts_toggle;
        self.library = other.library;
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CfgBuiltinKeymaps {
    pub scroll_up: Vec<u16>,
    pub scroll_down: Vec<u16>,
    pub page_up: Vec<u16>,
    pub page_down: Vec<u16>,
    pub beginning_of_ch: Vec<u16>,
    pub end_of_ch: Vec<u16>,
    pub table_of_contents: Vec<u16>,
    pub follow: Vec<u16>,
    pub quit: Vec<u16>,
}

impl Default for CfgBuiltinKeymaps {
    fn default() -> Self {
        Self {
            scroll_up: vec![259],                    // curses.KEY_UP
            scroll_down: vec![258],                  // curses.KEY_DOWN
            page_up: vec![262, 260],                 // curses.KEY_PPAGE, curses.KEY_LEFT
            page_down: vec![263, ' ' as u16, 261],   // curses.KEY_NPAGE, ord(" "), curses.KEY_RIGHT
            beginning_of_ch: vec![268],              // curses.KEY_HOME
            end_of_ch: vec![360],                    // curses.KEY_END
            table_of_contents: vec![9, '\t' as u16], // 9, ord("\t")
            follow: vec![10],                        // 10
            quit: vec![3, 27, 304],                  // 3, 27, 304
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Keymap {
    pub add_bookmark: Vec<u16>,
    pub beginning_of_ch: Vec<u16>,
    pub define_word: Vec<u16>,
    pub end_of_ch: Vec<u16>,
    pub enlarge: Vec<u16>,
    pub follow: Vec<u16>,
    pub help: Vec<u16>,
    pub jump_to_position: Vec<u16>,
    pub library: Vec<u16>,
    pub mark_position: Vec<u16>,
    pub metadata: Vec<u16>,
    pub next_chapter: Vec<u16>,
    pub open_image: Vec<u16>,
    pub page_down: Vec<u16>,
    pub page_up: Vec<u16>,
    pub prev_chapter: Vec<u16>,
    pub quit: Vec<u16>,
    pub regex_search: Vec<u16>,
    pub scroll_down: Vec<u16>,
    pub scroll_up: Vec<u16>,
    pub set_width: Vec<u16>,
    pub show_bookmarks: Vec<u16>,
    pub show_hide_progress: Vec<u16>,
    pub shrink: Vec<u16>,
    pub switch_color: Vec<u16>,
    pub tts_toggle: Vec<u16>,
    pub table_of_contents: Vec<u16>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_default() {
        let settings = Settings::default();
        assert_eq!(settings.default_viewer, "auto");
        assert_eq!(settings.dictionary_client, "auto");
        assert!(settings.show_progress_indicator);
        assert!(settings.page_scroll_animation);
        assert!(!settings.mouse_support);
        assert_eq!(settings.color_theme, ColorTheme::Default);
        assert!(!settings.seamless_between_chapters);
        assert_eq!(settings.preferred_tts_engine, Some("purr".to_string()));
        assert!(settings.tts_engine_args.is_empty());
        assert!(settings.kosync_auto_pull);
    }

    #[test]
    fn test_settings_serialization() {
        let settings = Settings::default();
        let serialized = serde_json::to_string(&settings).unwrap();
        let deserialized: Settings = serde_json::from_str(&serialized).unwrap();
        assert_eq!(settings, deserialized);
    }

    #[test]
    fn test_inline_images_setting() {
        assert_eq!(Settings::default().inline_images, InlineImages::Placeholder);
        let parsed: Settings = serde_json::from_str(r#"{"inline_images": "shown"}"#).unwrap();
        assert_eq!(parsed.inline_images, InlineImages::Shown);
        assert_eq!(InlineImages::Shown.next(), InlineImages::Placeholder);
    }

    #[test]
    fn test_kosync_auto_pull_setting() {
        let missing: Settings = serde_json::from_str("{}").unwrap();
        assert!(missing.kosync_auto_pull);

        let disabled: Settings = serde_json::from_str(r#"{"kosync_auto_pull": false}"#).unwrap();
        assert!(!disabled.kosync_auto_pull);
    }

    #[test]
    fn test_typography_settings_defaults_and_roundtrip() {
        let defaults = Settings::default();
        assert_eq!(defaults.paragraph_style, ParagraphStyle::Spaced);
        assert_eq!(defaults.line_spacing, LineSpacing::Single);
        assert!(!defaults.justify_text);

        let parsed: Settings = serde_json::from_str(
            r#"{"paragraph_style":"indented","line_spacing":"one-and-half","justify_text":true}"#,
        )
        .unwrap();
        assert_eq!(parsed.paragraph_style, ParagraphStyle::Indented);
        assert_eq!(parsed.line_spacing, LineSpacing::OneAndHalf);
        assert!(parsed.justify_text);
        assert_eq!(ParagraphStyle::Indented.next(), ParagraphStyle::Spaced);
        assert_eq!(LineSpacing::Double.next(), LineSpacing::Single);
    }

    #[test]
    fn test_settings_merge_full_override() {
        let mut base_settings = Settings::default();

        let mut override_settings = Settings::default();
        override_settings.mouse_support = true;
        override_settings.default_viewer = "feh".to_string();
        override_settings.page_scroll_animation = false;
        override_settings.color_theme = ColorTheme::Dark;
        override_settings.seamless_between_chapters = true;
        override_settings.preferred_tts_engine = Some("gtts".to_string());
        override_settings.tts_engine_args = vec!["--speed".to_string(), "1.5".to_string()];

        base_settings.merge(override_settings.clone());

        assert_eq!(base_settings.mouse_support, override_settings.mouse_support);
        assert_eq!(
            base_settings.default_viewer,
            override_settings.default_viewer
        );
        assert_eq!(
            base_settings.page_scroll_animation,
            override_settings.page_scroll_animation
        );
        assert_eq!(base_settings.color_theme, override_settings.color_theme);
        assert_eq!(
            base_settings.seamless_between_chapters,
            override_settings.seamless_between_chapters
        );
        assert_eq!(
            base_settings.preferred_tts_engine,
            override_settings.preferred_tts_engine
        );
        assert_eq!(
            base_settings.tts_engine_args,
            override_settings.tts_engine_args
        );
    }

    #[test]
    fn test_settings_merge_partial_override() {
        let mut base_settings = Settings::default();
        base_settings.mouse_support = true;
        base_settings.default_viewer = "custom_viewer".to_string();
        base_settings.preferred_tts_engine = Some("existing_tts".to_string());

        let mut override_settings = Settings::default();
        override_settings.mouse_support = false;
        override_settings.color_theme = ColorTheme::Light;
        override_settings.default_viewer = "should_override".to_string(); // This WILL override
        override_settings.preferred_tts_engine = Some("new_tts".to_string());

        base_settings.merge(override_settings);

        // Should be overridden (merge() overrides ALL fields from other)
        assert!(!base_settings.mouse_support);
        assert_eq!(base_settings.color_theme, ColorTheme::Light);
        assert_eq!(
            base_settings.preferred_tts_engine,
            Some("new_tts".to_string())
        );
        assert_eq!(base_settings.default_viewer, "should_override");

        // Should be from default (since override_settings had default values)
        assert!(base_settings.show_progress_indicator); // default value
        assert_eq!(base_settings.dictionary_client, "auto"); // default value
    }

    #[test]
    fn test_settings_merge_preserve_none_tts() {
        let mut base_settings = Settings::default();
        base_settings.preferred_tts_engine = Some("existing".to_string());
        base_settings.tts_engine_args = vec!["--old".to_string()];

        let mut override_settings = Settings::default();
        override_settings.preferred_tts_engine = None; // Explicit None
        override_settings.tts_engine_args = vec![]; // Empty vec

        base_settings.merge(override_settings);

        // Should preserve existing values when override has None/empty
        assert_eq!(
            base_settings.preferred_tts_engine,
            Some("existing".to_string())
        );
        assert_eq!(base_settings.tts_engine_args, vec!["--old".to_string()]);
    }

    #[test]
    fn test_cfg_default_keymaps_default() {
        let keymaps = CfgDefaultKeymaps::default();
        assert_eq!(keymaps.scroll_up, "k");
        assert_eq!(keymaps.scroll_down, "j");
        assert_eq!(keymaps.page_up, "h");
        assert_eq!(keymaps.page_down, "l");
        assert_eq!(keymaps.next_chapter, "L");
        assert_eq!(keymaps.prev_chapter, "H");
        assert_eq!(keymaps.beginning_of_ch, "g");
        assert_eq!(keymaps.end_of_ch, "G");
        assert_eq!(keymaps.shrink, "-");
        assert_eq!(keymaps.enlarge, "+");
        assert_eq!(keymaps.set_width, "=");
        assert_eq!(keymaps.metadata, "M");
        assert_eq!(keymaps.define_word, "d");
        assert_eq!(keymaps.table_of_contents, "t");
        assert_eq!(keymaps.follow, "f");
        assert_eq!(keymaps.open_image, "o");
        assert_eq!(keymaps.regex_search, "/");
        assert_eq!(keymaps.show_hide_progress, "s");
        assert_eq!(keymaps.mark_position, "m");
        assert_eq!(keymaps.jump_to_position, "`");
        assert_eq!(keymaps.add_bookmark, "b");
        assert_eq!(keymaps.show_bookmarks, "B");
        assert_eq!(keymaps.quit, "q");
        assert_eq!(keymaps.help, "?");
        assert_eq!(keymaps.switch_color, "c");
        assert_eq!(keymaps.tts_toggle, "!");
        assert_eq!(keymaps.library, "r");
    }

    #[test]
    fn test_cfg_default_keymaps_serialization() {
        let keymaps = CfgDefaultKeymaps::default();
        let serialized = serde_json::to_string(&keymaps).unwrap();
        let deserialized: CfgDefaultKeymaps = serde_json::from_str(&serialized).unwrap();
        assert_eq!(keymaps, deserialized);
    }

    #[test]
    fn test_cfg_default_keymaps_merge() {
        let mut base_keymaps = CfgDefaultKeymaps::default();

        let mut override_keymaps = CfgDefaultKeymaps::default();
        override_keymaps.scroll_up = "K".to_string();
        override_keymaps.quit = "Q".to_string();
        override_keymaps.help = "H".to_string();
        override_keymaps.metadata = "I".to_string();

        base_keymaps.merge(override_keymaps);

        assert_eq!(base_keymaps.scroll_up, "K");
        assert_eq!(base_keymaps.quit, "Q");
        assert_eq!(base_keymaps.help, "H");
        assert_eq!(base_keymaps.metadata, "I");

        // Should remain unchanged
        assert_eq!(base_keymaps.scroll_down, "j");
        assert_eq!(base_keymaps.page_up, "h");
        assert_eq!(base_keymaps.page_down, "l");
    }

    #[test]
    fn test_cfg_default_keymaps_complex_keys() {
        let mut keymaps = CfgDefaultKeymaps::default();

        // Test complex key combinations
        keymaps.scroll_up = "Ctrl+K".to_string();
        keymaps.page_down = "Space".to_string();
        keymaps.quit = "Ctrl+Q".to_string();
        keymaps.help = "F1".to_string();
        keymaps.regex_search = "Ctrl+F".to_string();

        assert_eq!(keymaps.scroll_up, "Ctrl+K");
        assert_eq!(keymaps.page_down, "Space");
        assert_eq!(keymaps.quit, "Ctrl+Q");
        assert_eq!(keymaps.help, "F1");
        assert_eq!(keymaps.regex_search, "Ctrl+F");
    }

    #[test]
    fn test_cfg_builtin_keymaps_default() {
        let keymaps = CfgBuiltinKeymaps::default();
        assert_eq!(keymaps.scroll_up, vec![259]);
        assert_eq!(keymaps.scroll_down, vec![258]);
        assert_eq!(keymaps.page_up, vec![262, 260]);
        assert_eq!(keymaps.page_down, vec![263, ' ' as u16, 261]);
        assert_eq!(keymaps.beginning_of_ch, vec![268]);
        assert_eq!(keymaps.end_of_ch, vec![360]);
        assert_eq!(keymaps.table_of_contents, vec![9, '\t' as u16]);
        assert_eq!(keymaps.follow, vec![10]);
        assert_eq!(keymaps.quit, vec![3, 27, 304]);
    }

    #[test]
    fn test_cfg_builtin_keymaps_serialization() {
        let keymaps = CfgBuiltinKeymaps::default();
        let serialized = serde_json::to_string(&keymaps).unwrap();
        let deserialized: CfgBuiltinKeymaps = serde_json::from_str(&serialized).unwrap();
        assert_eq!(keymaps, deserialized);
    }

    #[test]
    fn test_cfg_builtin_keymaps_custom() {
        let mut keymaps = CfgBuiltinKeymaps::default();

        // Test custom key codes
        keymaps.scroll_up = vec![100, 101];
        keymaps.quit = vec![27]; // Escape key
        keymaps.follow = vec![13]; // Enter key

        assert_eq!(keymaps.scroll_up, vec![100, 101]);
        assert_eq!(keymaps.quit, vec![27]);
        assert_eq!(keymaps.follow, vec![13]);

        // Other keys should remain default
        assert_eq!(keymaps.scroll_down, vec![258]);
        assert_eq!(keymaps.page_up, vec![262, 260]);
    }

    #[test]
    fn test_keymap_default() {
        let keymap = Keymap::default();

        // Test that the default struct initializes properly
        // Note: Vec<u16> fields default to empty vectors unless specifically initialized
        // This test verifies the struct can be created successfully
        assert!(keymap.add_bookmark.is_empty());
        assert!(keymap.quit.is_empty());
        assert!(keymap.scroll_up.is_empty());
        assert!(keymap.scroll_down.is_empty());
        assert!(keymap.beginning_of_ch.is_empty());
        assert!(keymap.end_of_ch.is_empty());
        assert!(keymap.table_of_contents.is_empty());
        assert!(keymap.follow.is_empty());
    }

    #[test]
    fn test_keymap_serialization() {
        let keymap = Keymap::default();
        let serialized = serde_json::to_string(&keymap).unwrap();
        let deserialized: Keymap = serde_json::from_str(&serialized).unwrap();
        assert_eq!(keymap, deserialized);
    }

    #[test]
    fn test_constants() {
        // Test that viewer preset list contains expected values
        assert!(VIEWER_PRESET_LIST.contains(&"feh"));
        assert!(VIEWER_PRESET_LIST.contains(&"imv"));
        assert!(VIEWER_PRESET_LIST.contains(&"xdg-open"));
        assert!(VIEWER_PRESET_LIST.len() > 0);

        // Test that dictionary preset list contains expected values
        assert!(DICT_PRESET_LIST.contains(&"sdcv"));
        assert!(DICT_PRESET_LIST.contains(&"dict"));
        assert!(DICT_PRESET_LIST.len() > 0);
    }
}
