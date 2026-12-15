//! Built-in Cogdesk appearance palettes. Rustio is the default Rust Theme v3.
use ratatui::style::Color;
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub name: &'static str, pub description: &'static str,
    pub bg: Color, pub panel: Color, pub accent: Color, pub muted: Color,
    pub selected: Color, pub border: Color,
}
pub const THEMES: [Theme; 4] = [
 Theme { name:"Rustio", description:"Graphite, copper and warm amber · Rust Theme v3", bg:Color::Rgb(12,15,19), panel:Color::Rgb(25,29,34), accent:Color::Rgb(218,119,54), muted:Color::Rgb(157,163,169), selected:Color::Rgb(74,45,29), border:Color::Rgb(92,59,39) },
 Theme { name:"Midnight", description:"Deep navy with electric blue accents", bg:Color::Rgb(10,16,28), panel:Color::Rgb(20,30,48), accent:Color::Rgb(79,166,255), muted:Color::Rgb(145,164,190), selected:Color::Rgb(30,62,91), border:Color::Rgb(48,65,86) },
 Theme { name:"Forest", description:"Dark evergreen with mint highlights", bg:Color::Rgb(12,20,18), panel:Color::Rgb(23,36,31), accent:Color::Rgb(91,190,137), muted:Color::Rgb(150,174,160), selected:Color::Rgb(31,68,51), border:Color::Rgb(52,91,69) },
 Theme { name:"Violet", description:"Charcoal with soft violet accents", bg:Color::Rgb(18,15,25), panel:Color::Rgb(32,26,43), accent:Color::Rgb(174,135,235), muted:Color::Rgb(169,158,187), selected:Color::Rgb(65,46,87), border:Color::Rgb(83,64,107) },
];
impl Theme {
 pub fn by_index(index:usize)->Self { THEMES[index.min(THEMES.len()-1)] }
 pub fn index_by_name(name:&str)->usize { THEMES.iter().position(|t|t.name.eq_ignore_ascii_case(name)).unwrap_or(0) }
}
