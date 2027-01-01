use panelkit::{Look, Palette, Theme};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Emblem {
    /// The number of the machine
    Name,
    Smiley,
    /// The smiley after midnight
    Evil,
}

impl Emblem {
    pub const ALL: [Emblem; 3] = [Emblem::Name, Emblem::Smiley, Emblem::Evil];

    pub fn name(self) -> &'static str {
        ["number", "smiley", "evil"][self as usize]
    }

    pub fn find(name: &str) -> Option<Self> {
        // Files from before the machines had names of their own say 303
        let name = if name == "303" { "number" } else { name };
        Self::ALL.into_iter().find(|e| e.name() == name)
    }

    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }
}

/// Case, look and emblem. The emblem is remembered for each case.
pub struct Skin {
    palettes: Vec<Palette>,
    pub choice: Choice,
    last_light: usize,
    /// Case that was asked for and is not there, and the one shown instead
    missing: Option<(String, usize)>,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Choice {
    pub case: usize,
    pub look: Look,
    pub emblems: Vec<Emblem>,
}

impl Default for Skin {
    fn default() -> Self {
        let mut skin = Skin {
            palettes: vec![],
            choice: Choice { case: 0, look: Look::Night, emblems: vec![] },
            last_light: 0,
            missing: None,
        };
        for text in [
            include_str!("../themes/silver.toml"),
            include_str!("../themes/yellow.toml"),
            include_str!("../themes/c64.toml"),
            include_str!("../themes/modded.toml"),
        ] {
            skin.add(toml::from_str(text).expect("built in theme"));
        }
        skin.pick_case_named("modded");
        skin
    }
}

impl Skin {
    /// A palette with the name of an existing one replaces it.
    pub fn add(&mut self, palette: Palette) {
        let emblem = Emblem::find(&palette.emblem).unwrap_or(Emblem::Name);
        match self.palettes.iter().position(|p| p.name == palette.name) {
            Some(i) => {
                self.palettes[i] = palette;
                self.choice.emblems[i] = emblem;
            }
            None => {
                self.palettes.push(palette);
                self.choice.emblems.push(emblem);
            }
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::new(&self.palettes[self.choice.case], self.choice.look)
    }

    /// Whether the case itself is dark, whatever the look makes of it.
    pub fn dark_case(&self) -> bool {
        self.palettes[self.choice.case].dark
    }

    pub fn cases(&self) -> Vec<&str> {
        self.palettes.iter().map(|p| p.name.as_str()).collect()
    }

    pub fn case_name(&self) -> &str {
        &self.palettes[self.choice.case].name
    }

    /// A theme file that is broken today may be repaired tomorrow, so its name is kept.
    pub fn case_to_save(&self) -> &str {
        match &self.missing {
            Some((name, instead)) if *instead == self.choice.case => name,
            _ => self.case_name(),
        }
    }

    pub fn emblem(&self) -> Emblem {
        self.choice.emblems[self.choice.case]
    }

    pub fn pick_case(&mut self, case: usize) {
        if case < self.palettes.len() {
            self.choice.case = case;
            if !self.palettes[case].dark {
                self.last_light = case;
            }
        }
    }

    pub fn pick_case_named(&mut self, name: &str) {
        if let Some(i) = self.palettes.iter().position(|p| p.name == name) {
            self.pick_case(i);
            self.missing = None;
        } else if !name.is_empty() {
            self.missing = Some((name.into(), self.choice.case));
        }
    }

    pub fn step_case(&mut self, by: i32) {
        self.pick_case((self.choice.case as i32 + by).rem_euclid(self.palettes.len() as i32) as usize);
    }

    pub fn step_look(&mut self, by: i32) {
        self.choice.look = Look::ALL[(self.choice.look as i32 + by).rem_euclid(4) as usize];
    }

    /// Between the first dark case and the light one used last.
    pub fn toggle_dark(&mut self) {
        if self.palettes[self.choice.case].dark {
            self.choice.case = self.last_light;
        } else if let Some(dark) = self.palettes.iter().position(|p| p.dark) {
            self.choice.case = dark;
        }
    }

    pub fn pick_emblem(&mut self, emblem: Emblem) {
        self.choice.emblems[self.choice.case] = emblem;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_themes_can_replace_built_in_ones() {
        let mut skin = Skin::default();
        let count = skin.cases().len();
        let text = include_str!("../themes/silver.toml");
        skin.add(toml::from_str(&text.replace("\"number\"", "\"smiley\"")).unwrap());
        assert_eq!(skin.cases().len(), count);
        skin.pick_case_named("silver");
        assert_eq!(skin.emblem(), Emblem::Smiley);
        skin.add(toml::from_str(&text.replace("silver", "mint")).unwrap());
        assert_eq!(skin.cases().len(), count + 1);
    }

    #[test]
    fn dark_mode_returns_to_the_last_light_case() {
        let mut skin = Skin::default();
        skin.pick_case_named("yellow");
        skin.toggle_dark();
        assert_eq!(skin.case_name(), "modded");
        skin.toggle_dark();
        assert_eq!(skin.case_name(), "yellow");
    }

    #[test]
    fn the_old_name_of_the_emblem_is_still_read() {
        assert!(Emblem::find("303") == Some(Emblem::Name));
        assert!(Emblem::find("number") == Some(Emblem::Name));
        assert!(Emblem::find("909").is_none());
    }

    /// Contrast as defined by the WCAG, from 1 to 21.
    fn contrast(a: panelkit::Rgb, b: panelkit::Rgb) -> f32 {
        let light = |c: panelkit::Rgb| {
            let [r, g, b] = c.0.map(|v| {
                let v = v / 255.0;
                if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
        };
        let (a, b) = (light(a), light(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn every_case_can_be_read() {
        let mut skin = Skin::default();
        for case in 0..skin.cases().len() {
            skin.pick_case(case);
            for look in Look::ALL {
                skin.choice.look = look;
                let (t, name) = (skin.theme(), format!("{} {}", skin.case_name(), look.name()));
                for paper in [t.hi, t.lo] {
                    let lamp = if t.dark { t.led } else { t.accent };
                    for (what, ink, least) in [("ink", t.ink, 4.5), ("dim", t.dim, 4.5), ("lamp", lamp, 3.0)]
                    {
                        let c = contrast(ink, paper);
                        assert!(c >= least, "{what} of {name}: {c}");
                    }
                }
            }
        }
    }
}
