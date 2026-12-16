#[derive(Clone)]
#[allow(non_camel_case_types)]
pub enum Colors {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    CYAN,
    BLUE,
    PURPLE,
    MAGENTA,
    PINK,
    WHITE,
    GRAY,
    BLACK,
    PASTEL_RED,
    PASTEL_CORAL,
    PASTEL_ORANGE,
    PASTEL_YELLOW,
    PASTEL_LIME,
    PASTEL_GREEN,
    PASTEL_MINT,
    PASTEL_CYAN,
    PASTEL_BLUE,
    PASTEL_PERIWINKLE,
    PASTEL_PURPLE,
    PASTEL_LILAC,
    PASTEL_PINK,
    PASTEL_ROSE,
    PASTEL_GRAY,
    PASTEL_SAND,
    PASTEL_SLATE,
}

impl Colors {
    pub fn to_string(&self) -> String {
        match self {
            Colors::RED => "#FF1111".into(),
            Colors::ORANGE => "#FF8811".into(),
            Colors::YELLOW => "#FFE111".into(),
            Colors::GREEN => "#11FF11".into(),
            Colors::CYAN => "#11FFFF".into(),
            Colors::BLUE => "#1111FF".into(),
            Colors::PURPLE => "#8811FF".into(),
            Colors::MAGENTA => "#FF11FF".into(),
            Colors::PINK => "#FF66AA".into(),
            Colors::WHITE => "#FFFFFF".into(),
            Colors::GRAY => "#888888".into(),
            Colors::BLACK => "#000000".into(),
            Colors::PASTEL_RED => "#FFB3B3".into(),
            Colors::PASTEL_CORAL => "#FFB89E".into(),
            Colors::PASTEL_ORANGE => "#FFCBA4".into(),
            Colors::PASTEL_YELLOW => "#FFF3B0".into(),
            Colors::PASTEL_LIME => "#C9EBA1".into(),
            Colors::PASTEL_GREEN => "#AEE8B4".into(),
            Colors::PASTEL_MINT => "#A3E8C8".into(),
            Colors::PASTEL_CYAN => "#A8EEF5".into(),
            Colors::PASTEL_BLUE => "#AEC6FF".into(),
            Colors::PASTEL_PERIWINKLE => "#CCCCFF".into(),
            Colors::PASTEL_PURPLE => "#D6BBEF".into(),
            Colors::PASTEL_LILAC => "#E8BFEF".into(),
            Colors::PASTEL_PINK => "#FFB3D9".into(),
            Colors::PASTEL_ROSE => "#F8BFC7".into(),
            Colors::PASTEL_GRAY => "#C9C9C9".into(),
            Colors::PASTEL_SAND => "#EAD9BC".into(),
            Colors::PASTEL_SLATE => "#BCC8D6".into(),
        }
    }
}

pub trait Widget {
    fn get_name(&self) -> &'static str;
    fn get_value(&self) -> String;
    fn get_color(&self) -> String;
    fn get_tooltip(&self) -> Option<String> {
        None
    }
    fn is_hidden(&self) -> bool;
    fn hide(&mut self);
    fn render(&self) -> String {
        if self.is_hidden() {
            return String::from("");
        }
        let mut builded: String = String::default();
        builded.push_str("{\"name\": \"");
        builded.push_str(self.get_name());
        builded.push_str("\", \"full_text\":\"");
        builded.push_str(&json_escape(&self.get_value()));
        builded.push_str("\", \"color\":\"");
        builded.push_str(&self.get_color());
        builded.push_str("\"");
        if let Some(tooltip) = self.get_tooltip() {
            builded.push_str(", \"tooltip\":\"");
            builded.push_str(&json_escape(&tooltip));
            builded.push_str("\"");
        }
        builded.push_str("},");
        builded
    }
    fn update(&mut self);
    fn click(&mut self, _button: u8, _double: bool) {}
}

pub trait WidgetMut {
    fn set_color(self, color: Colors) -> Self;
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' | '\r' | '\t' => out.push(' '),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

#[allow(nonstandart_style)]
pub struct zwaybar_config {
    pub(crate) widgets: Vec<Box<dyn Widget>>,
    pub(crate) kill_sibling: bool,
}

impl zwaybar_config {
    pub fn init() -> Self {
        Self {
            widgets: Vec::new(),
            kill_sibling: false,
        }
    }

    pub fn add_widget(mut self, w: Box<dyn Widget>) -> Self {
        self.widgets.push(w);
        self
    }
    pub fn kill_sibling(mut self, v: bool) -> Self {
        self.kill_sibling = v;
        self
    }
    pub fn build(self) -> Self {
        self
    }
}
