//! The keyboard layouts there are to choose from (xkeyboard-config's `evdev.xml`), and the
//! settings they're written as: comma lists of layouts and variants, and options.

use std::path::Path;

/// Where distributions keep the list.
const LISTS: [&str; 2] = ["/usr/share/X11/xkb/rules/evdev.xml", "/usr/local/share/X11/xkb/rules/evdev.xml"];

/// A layout, or one of its variants.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub layout: String,
    /// Empty: the plain one.
    pub variant: String,
    pub name: String,
}

impl Layout {
    /// One word for the pair, for a list to pick from.
    pub fn id(&self) -> String {
        format!("{}:{}", self.layout, self.variant)
    }
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// Each tag with the text that follows it.
fn tags(xml: &str) -> impl Iterator<Item = (&str, &str)> {
    xml.split('<').skip(1).filter_map(|part| {
        let (tag, text) = part.split_once('>')?;
        Some((tag.split_whitespace().next().unwrap_or(tag), text.trim()))
    })
}

/// The layouts in an `evdev.xml`, each with its variants after it.
pub fn parse(xml: &str) -> Vec<Layout> {
    let mut out = Vec::new();
    let (mut in_list, mut in_variant, mut in_item) = (false, false, false);
    let (mut layout, mut name, mut described) = (String::new(), String::new(), String::new());
    for (tag, text) in tags(xml) {
        match tag {
            "layoutList" => in_list = true,
            "/layoutList" => break,
            "variant" => in_variant = true,
            "/variant" => in_variant = false,
            "configItem" if in_list => in_item = true,
            "name" if in_item => name = unescape(text),
            "description" if in_item => described = unescape(text),
            "/configItem" if in_item => {
                in_item = false;
                if !in_variant {
                    layout = name.clone();
                }
                out.push(Layout { layout: layout.clone(), variant: if in_variant { name.clone() } else { String::new() }, name: described.clone() });
            }
            _ => {}
        }
    }
    out
}

pub fn available() -> Vec<Layout> {
    LISTS.iter().find_map(|p| std::fs::read_to_string(Path::new(p)).ok()).map(|x| parse(&x)).unwrap_or_default()
}

/// The pairs the two comma lists name.
pub fn chosen(layouts: &str, variants: &str) -> Vec<(String, String)> {
    let variants: Vec<&str> = variants.split(',').map(str::trim).collect();
    layouts.split(',').map(str::trim).enumerate().filter(|(_, l)| !l.is_empty()).map(|(i, l)| (l.to_string(), variants.get(i).copied().unwrap_or_default().to_string())).collect()
}

/// The comma lists for these pairs; the variants' is empty when none has one.
pub fn lists(chosen: &[(String, String)]) -> (String, String) {
    let layouts = chosen.iter().map(|c| c.0.as_str()).collect::<Vec<_>>().join(",");
    let variants = if chosen.iter().all(|c| c.1.is_empty()) { String::new() } else { chosen.iter().map(|c| c.1.as_str()).collect::<Vec<_>>().join(",") };
    (layouts, variants)
}

/// The option in `options` that begins with `group` (`grp:`, `caps:`, `compose:`).
pub fn option<'a>(options: &'a str, group: &str) -> &'a str {
    options.split(',').map(str::trim).find(|o| o.starts_with(group)).unwrap_or_default()
}

/// `options` with the one of that group replaced (empty: taken out); the others stay.
pub fn with_option(options: &str, group: &str, value: &str) -> String {
    let mut out: Vec<&str> = options.split(',').map(str::trim).filter(|o| !o.is_empty() && !o.starts_with(group)).collect();
    if !value.is_empty() {
        out.push(value);
    }
    out.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<xkbConfigRegistry><modelList><model><configItem><name>pc105</name><description>Generic</description></configItem></model></modelList>
<layoutList><layout><configItem><name>de</name><shortDescription>de</shortDescription><description>German</description></configItem>
<variantList><variant><configItem><name>nodeadkeys</name><description>German (no dead keys)</description></configItem></variant></variantList></layout>
<layout><configItem><name>us</name><description>English (US) &amp; more</description></configItem></layout></layoutList></xkbConfigRegistry>"#;

    #[test]
    fn layouts_and_their_variants_are_read() {
        let found: Vec<(String, String)> = parse(XML).iter().map(|l| (l.id(), l.name.clone())).collect();
        assert_eq!(found, [("de:".into(), "German".into()), ("de:nodeadkeys".into(), "German (no dead keys)".into()), ("us:".into(), "English (US) & more".into())]);
    }

    #[test]
    fn the_lists_line_up() {
        let c = chosen("us, de", ",nodeadkeys");
        assert_eq!(c, [("us".into(), String::new()), ("de".into(), "nodeadkeys".into())]);
        assert_eq!(lists(&c), ("us,de".into(), ",nodeadkeys".into()));
        assert_eq!(lists(&c[..1]), ("us".into(), String::new()));
    }

    #[test]
    fn one_option_is_replaced_and_the_rest_stay() {
        let o = "caps:escape,grp:alt_shift_toggle,terminate:ctrl_alt_bksp";
        assert_eq!(option(o, "grp:"), "grp:alt_shift_toggle");
        assert_eq!(with_option(o, "grp:", "grp:caps_toggle"), "caps:escape,terminate:ctrl_alt_bksp,grp:caps_toggle");
        assert_eq!(with_option(o, "caps:", ""), "grp:alt_shift_toggle,terminate:ctrl_alt_bksp");
    }
}
