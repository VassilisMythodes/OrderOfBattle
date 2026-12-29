//! Renders one unit mark to SVG, and a tree of marks to an order-of-battle chart. Pure string work
//! with no web APIs, so `cargo test` checks it natively.
//!
//! Layout follows military map symbols: a frame for the folk, an icon and two small marks inside,
//! size marks above, labels left and right. Everything is drawn on a 200 x 200 canvas around (100, 100).

use crate::art::{Art, Frame, FONT, FRAMES, ICONS, ICON_GROUPS, MOD1, MOD2, PIPS};
use crate::own;
use crate::imperial::{self, Style};
use crate::packs;
use crate::typefaces::{BLOCKLETTER, GRENZE, NORSE, STONECRAFT, VELTHOVEN};
use std::fmt::Write;

/// A round mark 16 across, cut as a dozen straight strokes: the dot of a NATO squad.
const DOT: &str = "M8,0 L6.93,4 L4,6.93 L0,8 L-4,6.93 L-6.93,4 L-8,0 L-6.93,-4 L-4,-6.93 L0,-8 L4,-6.93 L6.93,-4 Z";
/// The same struck through, the team or crew of NATO marks.
const RING: &str = "M8,0 L6.93,4 L4,6.93 L0,8 L-4,6.93 L-6.93,4 L-8,0 L-6.93,-4 L-4,-6.93 L0,-8 L4,-6.93 L6.93,-4 Z M-11,11 L11,-11";
/// A blob of sealing wax.
const WAX: &str = "M0,-22 L6.03,-18.55 L12.93,-17.8 L15.78,-11.46 L20.92,-6.8 L19.5,0 L20.92,6.8 L15.78,11.46 L12.93,17.8 L6.03,18.55 L0,22 L-6.03,18.55 L-12.93,17.8 L-15.78,11.46 L-20.92,6.8 L-19.5,0 L-20.92,-6.8 L-15.78,-11.46 L-12.93,-17.8 L-6.03,-18.55 Z";
/// The clear ground between a unit's honours and the size marks under them.
const HONOURS: f64 = 18.0;
/// The most letters a line of lettering is drawn with, however long the field that holds it.
pub const MAX_TEXT: usize = 48;
/// The most letters a label of a unit or a person is drawn with, on as many lines as they take: what its field holds.
pub const MAX_LABEL: usize = 240;
/// Drawn for a character the lettering has no glyph for.
const UNKNOWN: &str = "M1,1.5 L3,1.5 L3,4.5 L1,4.5 Z";
/// shortcut: the accented Latin letters of European languages are written without their accents, and letters of other
/// scripts as the box above. Add glyphs to the fonts when a label needs them.
#[rustfmt::skip]
const PLAIN: &[(&str, char)] = &[
    ("ÀÁÂÃÄÅĀĂĄ", 'A'), ("ÇĆĈĊČ", 'C'), ("ĎĐ", 'D'), ("ÈÉÊËĒĔĖĘĚ", 'E'), ("ĜĞĠĢ", 'G'), ("ĤĦ", 'H'), ("ÌÍÎÏĪĨĬĮİ", 'I'), ("Ĵ", 'J'), ("Ķ", 'K'), ("ĹĻĽŁ", 'L'),
    ("ÑŃŅŇ", 'N'), ("ÒÓÔÕÖØŌŎŐ", 'O'), ("ŔŖŘ", 'R'), ("ŚŜŞŠȘ", 'S'), ("ŢŤŦȚ", 'T'), ("ÙÚÛÜŪŨŬŮŰŲ", 'U'), ("Ŵ", 'W'), ("ÝŸŶ", 'Y'), ("ŹŻŽ", 'Z'),
    ("àáâãäåāăą", 'a'), ("çćĉċč", 'c'), ("ďđ", 'd'), ("èéêëēĕėęě", 'e'), ("ĝğġģ", 'g'), ("ĥħ", 'h'), ("ìíîïīĩĭįı", 'i'), ("ĵ", 'j'), ("ķ", 'k'), ("ĺļľł", 'l'),
    ("ñńņň", 'n'), ("òóôõöøōŏő", 'o'), ("ŕŗř", 'r'), ("śŝşšș", 's'), ("ţťŧț", 't'), ("ùúûüūũŭůűų", 'u'), ("ŵ", 'w'), ("ýÿŷ", 'y'), ("źżž", 'z'),
];

/// (id, label) of the affiliations. Every theme has a colour set for each, in this order.
pub const STANDINGS: &[(&str, &str)] = &[("kin", "Friendly"), ("foe", "Hostile"), ("neutral", "Neutral"), ("unknown", "Unknown")];

/// (id, label, mark, count). Marks: o = open pip, p = pip, b = bar, x = cross.
pub const SIZES: &[(&str, &str, char, usize)] = &[
    ("lone", "\u{25c7} Individual (hero or monster)", 'o', 1),
    ("band", "\u{25c6} Band", 'p', 1),
    ("file", "\u{25c6}\u{25c6} File", 'p', 2),
    ("troop", "\u{25c6}\u{25c6}\u{25c6} Troop", 'p', 3),
    ("company", "I Company", 'b', 1),
    ("regiment", "II Regiment", 'b', 2),
    ("cohort", "III Cohort", 'b', 3),
    ("battle", "X Battle (wing of an army)", 'x', 1),
    ("army", "XX Army / Throng", 'x', 2),
    ("host", "XXX Great host", 'x', 3),
    ("alliance", "XXXX Grand alliance", 'x', 4),
];

/// (id, label), the same in both modes.
pub const STATUSES: &[(&str, &str)] = &[
    ("present", "Present"),
    ("expected", "Planned or anticipated (dashed frame)"),
    ("bloodied", "Understrength (one slash)"),
    ("destroyed", "Destroyed (crossed out)"),
];

/// (id, label, what is written beside the frame). As in NATO marks these speak of elements: a unit
/// with units attached to it is reinforced, one with units detached from it reduced. A chart sets them
/// itself from the units under each one, besides any set here; losses are a status, not this.
pub const ADJUST: &[(&str, &str, &str)] = &[
    ("reinforced", "Reinforced (+)", "(+)"),
    ("reduced", "Reduced (-)", "(-)"),
    ("both", "Reinforced and reduced (\u{b1})", "(\u{b1})"),
];

/// (id, label) of the command relationships to the parent unit. The page lists the default, `ORGANIC`,
/// first, with no id. Organic and attached units are under the parent's command and count in its
/// strength. A unit in support or a detached unit does not. An individual, a hero in the ranks, is no unit:
/// the symbol of its unit carries it, and the unit's strength counts it already.
pub const RELATIONS: &[(&str, &str)] = &[("attached", "Attached"), ("support", "In support"), ("detached", "Detached"), ("embedded", "Embedded individual")];
/// Where `relation` counts the last of them.
const EMBEDDED: usize = 4;

/// (id, label) of the display options. The page lists the default, all labels, first, with no id. An
/// organisation chart hides each unit's direction of movement, location and date-time group. The other
/// two hide more of the labels.
pub const DISPLAYS: &[(&str, &str)] = &[("org", "Organisation chart"), ("names", "Designation and strength only"), ("nonotes", "All labels except notes")];

/// The displays that leave out each unit's direction of movement, and with it the key's arrow.
const STILL: &[&str] = &["org", "names"];
/// The labels each display leaves out, by its id.
const HIDDEN: &[(&str, &[&str])] =&[("org", &["sighted", "location"]), ("names", &["sighted", "location", "wargear", "commander", "notes", "throng", "motto", "deeds"]), ("nonotes", &["notes"])];

/// (id, label) of the chart's views. The page lists the default, the administrative chart, first, with no
/// id: every unit under the unit it is assigned to. The deployment chart draws each attached unit under
/// the unit it is attached to (`arrange`). For both, the page draws one of each: to `arrange` that view is the
/// administrative chart.
pub const VIEWS: &[(&str, &str)] = &[("deployment", "Deployment chart"), ("both", "Both side by side")];

/// (id, label) of the ways the units under a unit are laid out: `flow` picks one for the whole chart, and a
/// unit's `layout` one for the units under it. The page lists the defaults first, with no id: columns at the
/// lowest level only (`stacked`), and the same as the chart.
pub const LAYOUTS: &[(&str, &str)] = &[("horizontal", "Horizontal"), ("vertical", "Vertical")];

/// How wide a label may be, in the canvas's units and at the small size, before a chart that asks for it
/// (the look's `wrap`) breaks it onto two lines: some twenty block capitals.
pub(crate) const WRAP: f64 = 160.0;
/// How wide a line of a label may be that has more letters than one line is drawn with (`MAX_TEXT`), where labels are of
/// the full size: some thirty capitals.
const MEASURE: f64 = 400.0;

pub const FILLS: &[(&str, &str)] = &[
    ("light", "Light"),
    ("medium", "Medium"),
    ("dark", "Dark"),
    ("none", "No fill (coloured outline)"),
    ("custom", "Custom colour"),
];

/// The fields that are a unit's look, as against what it is, what it is called and where it stands:
/// what copying a look carries from one unit to another. Every field that dresses a unit is listed here.
pub const APPEARANCE: &[&str] = &["fill", "colour", "charge", "chargecolour", "livery", "colour2", "rim", "hatch", "colourname", "hand", "badge", "badgename"];

/// (id, label) of what the icon, the marks inside the frame and the inscription are drawn in; the page
/// lists the first, the mark's own ink, itself, with no id.
pub const CHARGES: &[(&str, &str)] = &[("custom", "Custom colour")];

/// (id, label) of the ways a unit's field is divided, the part each marks out in its second colour: the
/// livery of a Space Marine Chapter or a Dwarf clan. The page shows a None tile of its own ahead of them.
pub const LIVERIES: &[(&str, &str)] = &[
    ("perpale", "Vertical halves"),
    ("perfess", "Horizontal halves"),
    ("quarterly", "Quarters"),
    ("bend", "Diagonal band"),
    ("bendsinister", "Diagonal band, reversed"),
    ("pale", "Vertical band"),
    ("fess", "Horizontal band"),
    ("chief", "Top third"),
];

/// (id, label) of the weights of a frame's outline; the page lists the first, the plain line, itself.
pub const RIMS: &[(&str, &str)] = &[("heavy", "Heavy"), ("double", "Double")];

/// (id, label) of the hatchings laid over a field, or over the part a livery marks out: for the looks in
/// black and white, where colour tells nothing apart. The page lists the first, none, itself.
pub const HATCHES: &[(&str, &str)] = &[("diagonal", "Diagonal"), ("crossed", "Crossed"), ("upright", "Vertical")];

/// A unit's fields, as a link keeps them, dressed in the look of another's: its own fields but those of
/// `APPEARANCE`, then those of `from`. So `wear("", unit)` is a unit's look alone, and `wear(unit, "")`
/// all of it but its look.
pub fn wear(fields: &str, from: &str) -> String {
    let look = |f: &&str| APPEARANCE.contains(&f.split('=').next().unwrap_or_default());
    let own = fields.split('&').filter(|f| !f.is_empty() && !look(f));
    own.chain(from.split('&').filter(look)).collect::<Vec<_>>().join("&")
}

/// (id, label) of the letterings every label and title of a chart is written in: the even pen strokes
/// of a staff chart, Dwarf capitals carved in stone, the Empire's blackletter, which keeps small letters
/// as they are written, or capitals cut like runes. Each mode has its own, which a chart can change.
pub const LETTERINGS: &[(&str, &str)] = &[("military", "Military (single-stroke)"), ("stonecraft", "Dwarven Stonecraft (carved capitals)"), ("grenze", "Grenze Gotisch (blackletter)"), ("norse", "Norse (rune-style capitals)")];
/// The 40k mode's, with its own first: the title, marking and motto of a chart in blackletter, as they
/// are written, and the labels of its units in block capitals.
const GRIM_LETTERINGS: &[(&str, &str)] = &[("imperial", "Imperial (blackletter titles, block capitals)"), LETTERINGS[0], LETTERINGS[1]];

/// The looks of the fantasy mode, each unit in its folk's frame. The first is the look a new chart
/// starts in, and the colours the marks were drawn in before there were looks.
#[rustfmt::skip]
pub const LOOKS: &[Style] = &[
    Style { id: "plain", label: "Plain (full colour on white)", framing: "folk", paper: "#ffffff", ink: "#1c1612", line: "#8a7f6d",
        tones: [["#9cc3e6", "#4f8fcf", "#2d5f93"], ["#f0998d", "#d9503f", "#9c2f22"], ["#a9d6a0", "#57a85a", "#2f7038"], ["#f0d98a", "#e0b83c", "#a8841f"]],
        outline: false, lines: "solid", border: "none", crest: "none", seal: "none" },
    Style { id: "ledger", label: "Grudge ledger (red on vellum)", framing: "folk", paper: "#efe3c2", ink: "#2e1a10", line: "#9b2a1d",
        tones: [["#c8d0cf", "#8fa3a6", "#5b7276"], ["#e8b09e", "#c0583f", "#86291b"], ["#d2d4ae", "#a3a76b", "#6a6e3c"], ["#ecd49a", "#cfa64d", "#8f6c22"]],
        outline: false, lines: "double", border: "double", crest: "book", seal: "wax" },
    Style { id: "illuminated", label: "Illuminated manuscript (blue and gold)", framing: "folk", paper: "#f7efdc", ink: "#2b1d0e", line: "#b8902f",
        tones: [["#b9c9ea", "#4f6fb8", "#2a3f7e"], ["#eab0a6", "#b8392c", "#7d1c14"], ["#c6dcb8", "#6c9a52", "#3d6330"], ["#f0dc9a", "#d6aa3a", "#94701a"]],
        outline: false, lines: "double", border: "gothic", crest: "crown", seal: "wax" },
    Style { id: "ranger", label: "Ranger's map (coloured pencil)", framing: "folk", paper: "#e6e8d5", ink: "#283022", line: "#6b7752",
        tones: [["#c3d3ec", "#5b80c4", "#28509a"], ["#efbcb2", "#d65a48", "#b02a1a"], ["#c4e0bd", "#55a05a", "#2c7434"], ["#f0e1a6", "#d5ad3a", "#957414"]],
        outline: true, lines: "dashed", border: "rule", crest: "none", seal: "none" },
    Style { id: "runestone", label: "Runestone (light on slate)", framing: "folk", paper: "#2a2c2e", ink: "#e6e1d3", line: "#8f8a7c",
        tones: [["#34414d", "#45596b", "#5a7896"], ["#4d2a26", "#6e3530", "#94463c"], ["#34412f", "#46593e", "#5d7a50"], ["#4d4429", "#6b5d34", "#8f7c42"]],
        outline: false, lines: "solid", border: "gothic", crest: "axes", seal: "none" },
    Style { id: "forge", label: "Forge (gold on dark iron)", framing: "folk", paper: "#17120f", ink: "#f2d9a0", line: "#c0662a",
        tones: [["#232d38", "#33465a", "#4d6f94"], ["#3d1a12", "#62271a", "#b0482e"], ["#1f2a1b", "#2f4228", "#4e7040"], ["#3a2f12", "#5a481a", "#8f7426"]],
        outline: false, lines: "chain", border: "double", crest: "anvil", seal: "none" },
    Style { id: "mono", label: "Black and white (for printing)", framing: "folk", paper: "#ffffff", ink: "#000000", line: "#7a7a7a",
        tones: [["#ffffff", "#d0d0d0", "#909090"]; 4], outline: false, lines: "solid", border: "rule", crest: "none", seal: "none" },
];

/// (id, label, the icon drawn as the crest). Custom draws the chart's `crestown` field, a path or an image.
pub const CRESTS: &[(&str, &str, &str)] = &[("none", "None", ""), ("crown", "Crown", "lord"), ("axes", "Crossed axes", "foot"), ("anvil", "Anvil", "smith"), ("book", "Open book", "priest"), ("hold", "Fortress", "garrison"), ("own", "Custom", "")];

/// The tables one mode draws from.
pub struct Kit {
    pub(crate) frames: &'static [Frame],
    pub(crate) icons: &'static [Art],
    /// The headings the page sorts the icons under: see `art::ICON_GROUPS`.
    icon_groups: &'static [(&'static str, &'static str, &'static str, &'static str)],
    mod1: &'static [Art],
    mod2: &'static [Art],
    /// The kinds of honours, drawn in a row over the size marks.
    pips: &'static [Art],
    standings: &'static [(&'static str, &'static str)],
    sizes: &'static [(&'static str, &'static str, char, usize)],
    pub(crate) looks: &'static [Style],
    pub(crate) crests: &'static [(&'static str, &'static str, &'static str)],
    pub(crate) letterings: &'static [(&'static str, &'static str)],
    lettering: &'static str,
}

/// Written after a strength, "531 PERS", so that it is read neither as an echelon nor as vehicles.
const PERS: &str = "PERS";
/// The key's labels for the staff line, the bracket, the chevron, stacked frames, the arrow, and a strength.
const MARKS: [&str; 6] = ["Headquarters (staff line)", "Task force (bracket)", "Feint or dummy (dashed chevron)", "Identical units (stacked frames)", "Direction of movement", "PERS: personnel under command"];
/// The column headings of the key's strength table: formation, total personnel, HQ element, total equipment.
const HEADS: [&str; 4] = ["Formation", "Personnel", "HQ element", "Equipment"];

#[rustfmt::skip]
const FANTASY: Kit = Kit { frames: FRAMES, icons: ICONS, icon_groups: ICON_GROUPS, mod1: MOD1, mod2: MOD2, pips: PIPS, standings: STANDINGS, sizes: SIZES, looks: LOOKS, crests: CRESTS, letterings: LETTERINGS, lettering: "stonecraft" };
const GRIM: Kit = Kit {
    frames: imperial::SERVICES,
    icons: imperial::ICONS,
    icon_groups: imperial::ICON_GROUPS,
    mod1: imperial::MOD1,
    mod2: imperial::MOD2,
    pips: imperial::PIPS,
    standings: imperial::STANDINGS,
    sizes: imperial::SIZES,
    looks: imperial::STYLES,
    crests: imperial::CRESTS,
    letterings: GRIM_LETTERINGS,
    lettering: "imperial",
};

/// The tables of a mode: "40k" is Warhammer 40,000, a preset of the Family tree tab has those of the tab that it draws with,
/// and anything else is the fantasy folk.
pub(crate) fn kit(mode: &str) -> &'static Kit {
    match packs::pack(mode).map_or(mode, |pack| pack.base) {
        "40k" => &GRIM,
        _ => &FANTASY,
    }
}

/// The look a unit is drawn in: one of its mode's, and the first if it names none of them.
pub(crate) fn style(get: &dyn Fn(&str) -> String) -> &'static Style {
    let looks = kit(&get("mode")).looks;
    looks.iter().find(|s| s.id == get("style")).unwrap_or(&looks[0])
}

/// The paper of the look a unit is drawn in, for the page to lay under the pictures.
pub fn paper(get: &dyn Fn(&str) -> String) -> &'static str {
    style(get).paper
}

/// A chart-wide choice: what `key` asks for if `table` has it, else the look's own.
pub(crate) fn knob(get: &dyn Fn(&str) -> String, key: &str, own: &'static str, table: &[(&'static str, &'static str)]) -> &'static str {
    let v = get(key);
    table.iter().find(|t| t.0 == v).map_or(own, |t| t.0)
}

/// A typeface's letters as `typefaces` outlines them: (letter, the width of its room, outline).
pub(crate) type Face = &'static [(char, f64, &'static str)];

/// How a lettering draws its letters: with an even pen, or as the filled outlines of a typeface, in
/// capitals (true) or as they are written.
#[derive(Clone, Copy)]
pub(crate) enum Hand {
    Pen,
    Type(Face, bool),
}

/// The hand of a unit's labels or, with `title`, of its chart's title, marking and motto: as the chart
/// asks, or as its mode writes.
pub(crate) fn hand(get: &dyn Fn(&str) -> String, title: bool) -> Hand {
    let kit = kit(&get("mode"));
    match knob(get, "lettering", kit.lettering, kit.letterings) {
        "military" => Hand::Pen,
        "stonecraft" => Hand::Type(STONECRAFT, true),
        "grenze" => Hand::Type(GRENZE, false),
        "norse" => Hand::Type(NORSE, true),
        _ if title => Hand::Type(VELTHOVEN, false),
        _ => Hand::Type(BLOCKLETTER, true),
    }
}

/// The frame a unit is drawn in, and the place of its standing in the table. A NATO look shapes the
/// frame by standing, a plain one draws every unit in the friendly box, and the others by folk or service.
fn frame_of(get: &dyn Fn(&str) -> String) -> (&'static Frame, usize) {
    let kit = kit(&get("mode"));
    let standing = get("standing");
    let rank = kit.standings.iter().position(|s| s.0 == standing).unwrap_or(0);
    let folk = get("folk");
    let frame = match knob(get, "frames", style(get).framing, imperial::FRAMINGS) {
        "app6" => &imperial::APP6[rank],
        "plain" => &imperial::APP6[0],
        _ => kit.frames.iter().find(|f| f.id == folk).unwrap_or(&kit.frames[0]),
    };
    (frame, rank)
}

/// Every pick-one option of a mode as (field name, [(id, label)]), so the page is built from the same tables.
pub fn choices(mode: &str) -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let kit = kit(mode);
    let art = |t: &'static [Art]| t.iter().map(|a| (a.id, a.label)).collect::<Vec<_>>();
    let mut all = vec![
        ("folk", kit.frames.iter().map(|f| (f.id, f.label)).collect()),
        ("icon", art(kit.icons)),
        ("standing", kit.standings.to_vec()),
        ("mod1", art(kit.mod1)),
        ("mod2", art(kit.mod2)),
        ("size", kit.sizes.iter().map(|s| (s.0, s.1)).collect()),
        ("status", STATUSES.to_vec()),
        ("adjust", ADJUST.iter().map(|a| (a.0, a.1)).collect()),
        ("fill", FILLS.to_vec()),
        ("style", kit.looks.iter().map(|s| (s.id, s.label)).collect()),
        ("lines", imperial::LINES.to_vec()),
        ("border", imperial::BORDERS.to_vec()),
        ("crest", kit.crests.iter().map(|c| (c.0, c.1)).collect()),
        ("seal", imperial::SEALS.to_vec()),
        ("lettering", kit.letterings.to_vec()),
        ("relation", RELATIONS.to_vec()),
        ("display", DISPLAYS.to_vec()),
        ("view", VIEWS.to_vec()),
        ("flow", LAYOUTS.to_vec()),
        ("layout", LAYOUTS.to_vec()),
        ("charge", CHARGES.to_vec()),
        ("livery", LIVERIES.to_vec()),
        ("rim", RIMS.to_vec()),
        ("hatch", HATCHES.to_vec()),
        // a unit's own lettering; the page lists the first, the chart's, itself, with no id
        ("hand", kit.letterings.to_vec()),
        ("pip", art(kit.pips)),
    ];
    // the fantasy folk keep their own frames in every look
    if mode == "40k" {
        all.push(("frames", imperial::FRAMINGS.to_vec()));
    }
    all
}

/// The headings a picker of a mode sorts its choices under, as `art::ICON_GROUPS` has them: only the unit types have any.
pub fn groups(mode: &str, name: &str) -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    if name == "icon" && packs::pack(mode).is_none() {
        kit(mode).icon_groups
    } else {
        &[]
    }
}

/// `t` in small letters without accents or apostrophes, with a space before each word: "T'au Empire" is " tau empire".
fn plain(t: &str) -> String {
    let words = t.split_whitespace().flat_map(|w| std::iter::once(' ').chain(letters(w, false)));
    words.filter(|c| *c != '\'').map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect::<String>().to_lowercase()
}

/// Whether the page shows each unit type of a mode, in the table's order: those of `category`, or of all with none, that have
/// every word to `find`, each somewhere in the name or at the start of a word of the headings.
pub fn sift(mode: &str, category: &str, find: &str) -> Vec<bool> {
    let (kit, find) = (kit(mode), plain(find));
    let (mut listed, mut headings) = (false, String::new());
    let shown = kit.icons.iter().map(|icon| {
        if let Some(g) = kit.icon_groups.iter().find(|g| g.0 == icon.id) {
            (listed, headings) = (category.is_empty() || g.2 == category, plain(&format!("{} {}", g.2, g.3)));
        }
        let name = plain(icon.label);
        listed && find.split_whitespace().all(|w| name.contains(w) || headings.contains(&format!(" {w}")))
    });
    shown.collect()
}

/// What a unit's type is called, if it has one.
pub fn kind(get: &dyn Fn(&str) -> String) -> Option<&'static str> {
    let icon = get("icon");
    kit(&get("mode")).icons.iter().find(|a| a.id == icon).map(|a| a.label)
}

/// Escapes text for use inside HTML or SVG markup, and drops the characters XML cannot carry at all:
/// one stray control character would make the saved SVG unreadable.
pub fn esc(s: &str) -> String {
    let clean: String = s.chars().filter(|c| !c.is_control() && !matches!(c, '\u{fffe}' | '\u{ffff}')).collect();
    clean.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// A colour as a field gives it, if it is one: `#` and six hex digits. Nothing else that a link or a
/// file puts in a colour field reaches the drawing, where it could break out of its attribute.
pub(crate) fn hex(c: &str) -> Option<&str> {
    (c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())).then_some(c)
}

/// The colours of its own a unit wears, in lower case, each only while the choice that calls for it is
/// made: a colour well always sends a colour, so that one is set says nothing.
pub fn worn(get: &dyn Fn(&str) -> String) -> Vec<String> {
    let on = [get("fill") == "custom", LIVERIES.iter().any(|l| l.0 == get("livery")), get("charge") == "custom"];
    ["colour", "colour2", "chargecolour"].into_iter().zip(on).filter(|w| w.1).filter_map(|w| hex(&get(w.0)).map(str::to_lowercase)).collect()
}

/// The most a picture a unit wears may take, in characters. The page shrinks every picture until it fits.
pub const MAX_PICTURE: usize = 65_536;

/// The most pixels a picture may have, which is the most that the page's own have.
const MAX_PIXELS: f64 = 160e3;

/// The fields a picture may stand in: a unit's own icon and badge and the chart's crest, each of which can hold a device
/// as well, and the image over a unit or a person. No other field takes a picture, however a link or a file fills it.
pub const DEVICES: &[&str] = &["emblem", "badge", "crestown", "image"];

/// A picture as a field gives it, if it is one: a PNG, JPEG or WebP data URL in base64, no longer than
/// `MAX_PICTURE`. Nothing else reaches an `<image>`, where it could break out of its attribute, or
/// send the browser off to fetch something from elsewhere whenever the chart is looked at.
pub fn picture(v: &str) -> Option<&str> {
    let body = ["data:image/png;base64,", "data:image/jpeg;base64,", "data:image/webp;base64,"].iter().find_map(|p| v.strip_prefix(p))?;
    let data = body.trim_end_matches('=');
    let base64 = !data.is_empty() && body.len() - data.len() <= 2 && data.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/');
    // a few letters can unpack to a picture of a gigabyte, which would freeze the page
    (base64 && v.len() <= MAX_PICTURE && pixels(v).is_some_and(|(w, h)| w * h <= MAX_PIXELS)).then_some(v)
}

/// The width and height of a picture in pixels, as its file says, or none if it is no PNG, JPEG or WebP.
fn pixels(picture: &str) -> Option<(f64, f64)> {
    let text = picture.split_once(',')?.1.as_bytes();
    let six = |i: usize| BASE64.iter().position(|b| Some(b) == text.get(i).map(|c| match c { b'+' => &b'-', b'/' => &b'_', c => c }));
    // four letters are three bytes. Only the bytes asked for are read, as a picture has some fifty thousand letters
    let get = |i: usize| Some((six(i / 3 * 4 + i % 3)? << (2 + i % 3 * 2) | six(i / 3 * 4 + i % 3 + 1)? >> (4 - i % 3 * 2)) as u8);
    let two = |i: usize| Some([get(i)?, get(i + 1)?]);
    let (big, little) = (|i| two(i).map(u16::from_be_bytes), |i| two(i).map(u16::from_le_bytes));
    let (w, h) = match (get(0)?, get(15)?) {
        // a PNG, a JPEG, in which the size stands in the first part that is a frame, and the three kinds of WebP.
        // The first and the last kind have room for a size of more than two bytes, which is none here
        (0x89, _) if [two(12)?, two(14)?, two(16)?, two(20)?] == [*b"IH", *b"DR", [0, 0], [0, 0]] => (big(18)?, big(22)?),
        (0xFF, _) => {
            let (mut at, mut parts) = (2, 0);
            loop {
                parts += 1;
                match (get(at)?, get(at + 1)?) {
                    (0xFF, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) => break (big(at + 7)?, big(at + 5)?),
                    // a photo has a dozen parts ahead of its size, and a file of thousands would take long at every redraw
                    (0xFF, 0xC4 | 0xC8 | 0xCC | 0xDA..=0xFE) if parts < 64 => at += 2 + usize::from(big(at + 2)?),
                    // a browser reads on past anything else, to a size that is not seen here
                    _ => return None,
                }
            }
        }
        (b'R', b'X') if (get(26)?, get(29)?) == (0, 0) => (little(24)?.saturating_add(1), little(27)?.saturating_add(1)),
        (b'R', b'L') => ((little(21)? & 0x3FFF) + 1, (little(22)? >> 6 | little(23)? >> 8 << 10 & 0x3FFF) + 1),
        (b'R', b' ') => (little(26)? & 0x3FFF, little(28)? & 0x3FFF),
        _ => return None,
    };
    (w > 0 && h > 0).then(|| (w.into(), h.into()))
}

/// How large a picture is drawn as the image of a unit or a person: as large as fits 150 by 200. Its box has the picture's
/// shape, or blank ground would part it from the lines that end at it.
fn fitted(picture: &str) -> (f64, f64) {
    let (w, h) = pixels(picture).unwrap_or((1.0, 1.0));
    let k = (150.0 / w).min(200.0 / h);
    (w * k, h * k)
}

/// The image that a unit or a person has in place of the symbol, if that is what its fields ask for: its drawing, the middle
/// of it where a frame has its own, and its box, as left, top, right and bottom. What is no picture replaces nothing.
pub(crate) fn instead(get: &dyn Fn(&str) -> String) -> Option<(String, [f64; 4])> {
    if get("imageonly") != "1" {
        return None;
    }
    let image = get("image");
    let mut c = Canvas { out: String::new(), bb: [f64::MAX, f64::MAX, f64::MIN, f64::MIN], ink: "", hand: Hand::Pen, dry: false };
    c.paste(picture(&image)?, 100.0, 100.0, fitted(&image));
    Some((c.out, c.bb))
}

/// The corners of a box, as left, top, right and bottom.
fn corners([l, t, r, b]: [f64; 4]) -> Vec<(f64, f64)> {
    vec![(l, t), (r, t), (r, b), (l, b)]
}

/// A unit's fields as far as the chart shows them. An image that has `replaced` its symbol leaves none but how the chart is
/// drawn, how many units it stands for and how it is joined to the unit above it.
fn visible<'a>(get: &'a dyn Fn(&str) -> String, replaced: bool) -> impl Fn(&str) -> String + 'a {
    move |k: &str| if replaced && !["mode", "style", "scale", "stack", "relation", "units"].contains(&k) { String::new() } else { get(k) }
}

/// The symbol in words, e.g. "Dwarf, Infantry, II Regiment, Ironguard".
pub fn describe(get: &dyn Fn(&str) -> String) -> String {
    let (kit, folk) = (kit(&get("mode")), get("folk"));
    let folk = kit.frames.iter().find(|f| f.id == folk).map(|f| f.label.to_string());
    let written = |key: &str| named(get, key);
    // an echelon is called as the chart's setting calls it
    let size = get("size");
    let echelon = kit.sizes.iter().find(|s| s.0 == size).map(|s| sizename(get, s.0).unwrap_or_else(|| s.1.to_string()));
    // an echelon written out is drawn in place of its marks, and takes that place here too
    let parts = [folk, icon_words(get), written("sizetext").or(echelon), written("name")];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    if parts.is_empty() { "Unit symbol".into() } else { parts.join(", ") }
}

/// What a unit shows in its frame, in words. An inscription is drawn in place of the icon, its own device too, so each takes
/// that place here too: a device by its name, or by none, since it is no icon.
fn icon_words(get: &dyn Fn(&str) -> String) -> Option<String> {
    named(get, "inscription").or(if emblem(get) { named(get, "emblemname") } else { kind(get).map(str::to_string) })
}

/// What a unit writes in field `key`, trimmed and cut to one line's letters, if it writes anything: a name it
/// gives one of its own things for the key and its title.
pub(crate) fn named(get: &dyn Fn(&str) -> String, key: &str) -> Option<String> {
    capped(get, key, MAX_TEXT)
}

/// What a unit writes in field `key`, trimmed and cut to `most` letters, if it writes anything.
fn capped(get: &dyn Fn(&str) -> String, key: &str, most: usize) -> Option<String> {
    Some(get(key).trim().chars().take(most).collect::<String>()).filter(|t| !t.is_empty())
}

/// Whether a field's device or picture draws anything, as `Canvas::device` would draw it.
pub(crate) fn draws(v: &str) -> bool {
    picture(v).is_some() || own::parse(v, 72.0, 48.0) != Default::default()
}

/// Whether a unit wears its own device as its icon: its emblem draws, and no inscription covers it.
fn emblem(get: &dyn Fn(&str) -> String) -> bool {
    get("inscription").trim().is_empty() && draws(&get("emblem"))
}

/// How many honours a unit wears, as `render` reads them: a number from 0 to 10.
fn honours(get: &dyn Fn(&str) -> String) -> usize {
    get("pips").trim().parse::<f64>().ok().filter(|n| n.is_finite()).map_or(0, |n| n.clamp(0.0, 10.0) as usize)
}

/// What the chart's setting calls echelon `id`, as the look's `sizenames` says: pairs such as
/// `company=Clan, regiment=Great clan`, each an echelon's id, in any case and spaced as one likes, and its
/// name. A pair it cannot read is passed over.
pub(crate) fn sizename(get: &dyn Fn(&str) -> String, id: &str) -> Option<String> {
    let bare = |k: &str| k.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let names = get("sizenames");
    let pair = names.split(',').filter_map(|p| p.split_once('=')).find(|p| bare(p.0) == id && !p.1.trim().is_empty())?;
    Some(pair.1.trim().chars().take(MAX_TEXT).collect())
}

/// An echelon's label without the marks it starts with: "II Battalion" is "Battalion".
fn echelon(label: &str) -> &str {
    label.split_once(' ').map_or(label, |w| w.1)
}

/// The characters a label is drawn with: in capitals if `caps`, the curly quotes and long dashes that
/// phones type as their plain forms, and never more than `MAX_TEXT` of them. An accent typed after its
/// letter, a soft hyphen and a character of no width are left out.
fn letters(t: &str, caps: bool) -> Vec<char> {
    let t = if caps { t.trim().to_uppercase() } else { t.trim().replace('ß', "ss") };
    t.chars()
        .filter(|c| !matches!(c, '\u{300}'..='\u{36f}' | '\u{ad}' | '\u{200b}'..='\u{200d}'))
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{2032}' | '`' | '\u{b4}' => '\'',
            '\u{201c}' | '\u{201d}' | '\u{201e}' | '\u{2033}' => '"',
            '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
            // almost every letter is a plain one, and a large chart measures its labels many times
            c if c.is_ascii() => c,
            c => PLAIN.iter().find(|p| p.0.contains(c)).map_or(c, |p| p.1),
        })
        .take(MAX_TEXT)
        .collect()
}

/// The letters of `t` in `hand`, each with where it starts along the line, and the length of the line,
/// all in font grid units. A typeface gives each letter the room it was cut for. The pen gives every
/// letter its own width, so that an I does not stand in a gap.
fn set(t: &str, hand: Hand) -> (Vec<(&'static str, f64)>, f64) {
    let (mut run, mut x) = (vec![], 0.0);
    if let Hand::Type(face, caps) = hand {
        for ch in letters(t, caps) {
            let ch = if ch.is_whitespace() { ' ' } else { ch };
            // a letter the typeface has not is the box, in a room as wide as the pen's
            let (room, glyph) = face.iter().find(|g| g.0 == ch).map_or((4.0, UNKNOWN), |g| (g.1, g.2));
            if !glyph.is_empty() {
                run.push((glyph, x));
            }
            x += room;
        }
        return (run, x);
    }
    let gap = 1.5;
    for ch in letters(t, true) {
        if ch.is_whitespace() {
            x += 2.5;
            continue;
        }
        let glyph = FONT.iter().find(|g| g.0 == ch).map_or(UNKNOWN, |g| g.1);
        let (lo, hi) = points(glyph).iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.0), r.1.max(p.0)));
        run.push((glyph, x - lo));
        x += hi - lo + gap;
    }
    (run, (x - gap).max(0.0))
}

/// A file-name-safe version of `describe`: letters and digits kept, everything else a single dash.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars().flat_map(char::to_lowercase) {
        if ch.is_alphanumeric() {
            out.push(ch);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

pub(crate) fn round(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Writes `round(v)` just as `{}` would, but in whole numbers, which takes a third of the time: a large chart has a million.
fn num(out: &mut String, v: f64) {
    let h = (v * 100.0).round();
    if h.is_nan() || h.abs() >= 1e15 {
        let _ = write!(out, "{}", h / 100.0);
        return;
    }
    if h.is_sign_negative() {
        out.push('-');
    }
    let (int, frac) = (h.abs() as u64 / 100, h.abs() as u64 % 100);
    let _ = write!(out, "{int}");
    if frac != 0 {
        out.extend(['.', (b'0' + (frac / 10) as u8) as char, (b'0' + (frac % 10) as u8) as char]);
        if out.ends_with('0') {
            out.pop();
        }
    }
}

/// Path `d` stretched `sx` times across and `sy` times down.
fn stretch(d: &str, sx: f64, sy: f64) -> String {
    let at = |t: &str| t.split_once(',').map(|(x, y)| (x.parse().unwrap_or(0.0) * sx, y.parse().unwrap_or(0.0) * sy));
    let moved = d.split(' ').map(|t| match t.get(1..).and_then(at) {
        Some((x, y)) => format!("{}{},{}", &t[..1], round(x), round(y)),
        None => t.to_string(),
    });
    moved.collect::<Vec<_>>().join(" ")
}

pub(crate) fn points(d: &str) -> Vec<(f64, f64)> {
    d.split(' ')
        .filter_map(|t| t.get(1..)?.split_once(','))
        .filter_map(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)))
        .collect()
}

/// Top and bottom of the outline `pts` along the vertical line at `x` (its whole height if the line misses it).
pub(crate) fn span(pts: &[(f64, f64)], x: f64) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for (i, a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        if a.0 != b.0 && (a.0 - x) * (b.0 - x) <= 0.0 {
            let y = a.1 + (x - a.0) / (b.0 - a.0) * (b.1 - a.1);
            lo = lo.min(y);
            hi = hi.max(y);
        }
    }
    if lo > hi {
        pts.iter().fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.1), r.1.max(p.1)))
    } else {
        (lo, hi)
    }
}

/// Where the mitred corners of the closed outline `pts` come to a point when it is stroked `width`
/// wide. A sharp corner, such as a goblin's ear, reaches well past the outline itself; one too
/// sharp for the mitre limit of 4 is cut off flat and has no tip.
pub(crate) fn tips(pts: &[(f64, f64)], width: f64) -> impl Iterator<Item = (f64, f64)> + '_ {
    let unit = |x: f64, y: f64| (x / x.hypot(y), y / x.hypot(y));
    (0..pts.len()).filter_map(move |i| {
        let (a, p, b) = (pts[(i + pts.len() - 1) % pts.len()], pts[i], pts[(i + 1) % pts.len()]);
        let (u, v) = (unit(p.0 - a.0, p.1 - a.1), unit(b.0 - p.0, b.1 - p.1));
        let reach = width / 2.0 * (2.0 / (1.0 + u.0 * v.0 + u.1 * v.1)).sqrt();
        let out = unit(u.0 - v.0, u.1 - v.1);
        (reach <= width * 2.0 && out.0.is_finite()).then_some((p.0 + out.0 * reach, p.1 + out.1 * reach))
    })
}

/// The closed outlines a frame is filled through: each of its subpaths, an open one as closed as a fill
/// closes it, or for a frame cut with gaps, as the spirits' is, the whole of it closed across them.
fn rings(d: &str) -> Vec<Vec<(f64, f64)>> {
    if d.contains('Z') {
        d.split('M').filter(|s| !s.trim().is_empty()).map(|s| points(&format!("M{s}"))).collect()
    } else {
        vec![points(d)]
    }
}

/// The part of the closed outline `ring` on the side of the line through `o` that `n` points to. A
/// concave outline may come back with bridges of no width along the cut, which paint nothing.
fn clip(ring: &[(f64, f64)], o: (f64, f64), n: (f64, f64)) -> Vec<(f64, f64)> {
    let side = |p: (f64, f64)| (p.0 - o.0) * n.0 + (p.1 - o.1) * n.1;
    let mut out = vec![];
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            out.push(a);
        }
        if (sa >= 0.0) != (sb >= 0.0) {
            let t = sa / (sa - sb);
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

/// The parts of a field that livery `id` gives its second colour, each as the half-planes it is cut to
/// (a point on the cut, and the way into the part), laid on the frame's box `b`: left, top, right, bottom.
fn division(id: &str, b: [f64; 4]) -> Vec<Vec<((f64, f64), (f64, f64))>> {
    let (w, h, m) = (b[2] - b[0], b[3] - b[1], ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0));
    // the part within `t` of the middle, across the way `n`
    let band = |n: (f64, f64), t: f64| vec![((m.0 + n.0 * t, m.1 + n.1 * t), (-n.0, -n.1)), ((m.0 - n.0 * t, m.1 - n.1 * t), n)];
    let long = w.hypot(h);
    match id {
        "perpale" => vec![vec![(m, (1.0, 0.0))]],
        "perfess" => vec![vec![(m, (0.0, 1.0))]],
        "quarterly" => vec![vec![(m, (1.0, 0.0)), (m, (0.0, -1.0))], vec![(m, (-1.0, 0.0)), (m, (0.0, 1.0))]],
        // a band from corner to corner of the box, a third of its shorter side wide
        "bend" => vec![band((-h / long, w / long), w.min(h) / 6.0)],
        "bendsinister" => vec![band((h / long, w / long), w.min(h) / 6.0)],
        "pale" => vec![band((1.0, 0.0), w / 6.0)],
        "fess" => vec![band((0.0, 1.0), h / 6.0)],
        "chief" => vec![vec![((m.0, b[1] + h / 3.0), (0.0, -1.0))]],
        _ => vec![],
    }
}

/// Lines `gap` apart that run the way `dir` (of length 1), cut to the closed outlines `rings`, as a path.
fn hatching(rings: &[Vec<(f64, f64)>], dir: (f64, f64), gap: f64) -> String {
    let across = (-dir.1, dir.0);
    let dot = |p: (f64, f64), a: (f64, f64)| p.0 * a.0 + p.1 * a.1;
    let (lo, hi) = rings.iter().flatten().fold((f64::MAX, f64::MIN), |r, &p| (r.0.min(dot(p, across)), r.1.max(dot(p, across))));
    let mut d = String::new();
    let mut t = (lo / gap).ceil() * gap;
    while t <= hi {
        for ring in rings {
            // where the line crosses the outline, in order along it: inside between each pair
            let mut cuts = vec![];
            for (i, &a) in ring.iter().enumerate() {
                let b = ring[(i + 1) % ring.len()];
                let (sa, sb) = (dot(a, across) - t, dot(b, across) - t);
                if (sa < 0.0) != (sb < 0.0) {
                    let k = sa / (sa - sb);
                    cuts.push(dot((a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k), dir));
                }
            }
            cuts.sort_by(f64::total_cmp);
            for pair in cuts.chunks_exact(2) {
                let at = |s: f64| (round(across.0 * t + dir.0 * s), round(across.1 * t + dir.1 * s));
                let ((x0, y0), (x1, y1)) = (at(pair[0]), at(pair[1]));
                let _ = write!(d, "M{x0},{y0} L{x1},{y1} ");
            }
        }
        t += gap;
    }
    d
}

/// The attribute that dashes the closed outline `pts`, stretched a little so that a whole number of dashes goes round it.
pub(crate) fn dashes(pts: &[(f64, f64)]) -> String {
    let around: f64 = (0..pts.len()).map(|i| (pts[i].0 - pts[(i + 1) % pts.len()].0).hypot(pts[i].1 - pts[(i + 1) % pts.len()].1)).sum();
    let k = around / (around / 19.0).round().max(1.0) / 19.0;
    format!(" stroke-dasharray=\"{} {}\"", round(12.0 * k), round(7.0 * k))
}

/// A drawing under way. Its ink may be a colour a unit's field gives, so it lives no longer than the
/// fields it was read from.
pub(crate) struct Canvas<'a> {
    pub(crate) out: String,
    /// Bounding box of everything drawn so far: left, top, right, bottom.
    pub(crate) bb: [f64; 4],
    pub(crate) ink: &'a str,
    /// How its lettering is drawn.
    pub(crate) hand: Hand,
    /// Only measuring: the bounding box grows just as it would, and no path is written.
    pub(crate) dry: bool,
}

impl Canvas<'_> {
    /// Scales path `d` by `s`, moves it by (tx, ty) and grows the bounding box by `pad` around it.
    pub(crate) fn place(&mut self, d: &str, s: f64, tx: f64, ty: f64, pad: f64) -> String {
        let mut out = String::new();
        for tok in d.split(' ') {
            match tok.get(1..).and_then(|rest| rest.split_once(',')) {
                Some((x, y)) => {
                    let x = x.parse::<f64>().unwrap_or(0.0) * s + tx;
                    let y = y.parse::<f64>().unwrap_or(0.0) * s + ty;
                    self.bb = [self.bb[0].min(x - pad), self.bb[1].min(y - pad), self.bb[2].max(x + pad), self.bb[3].max(y + pad)];
                    if !self.dry {
                        out.push_str(&tok[..1]);
                        num(&mut out, x);
                        out.push(',');
                        num(&mut out, y);
                        out.push(' ');
                    }
                }
                None if tok == "Z" && !self.dry => out.push_str("Z "),
                None => {}
            }
        }
        out.truncate(out.trim_end().len());
        out
    }

    pub(crate) fn stroke(&mut self, d: &str, s: f64, tx: f64, ty: f64, width: f64, more: &str) {
        let d = self.place(d, s, tx, ty, width / 2.0);
        if !d.is_empty() {
            let _ = write!(self.out, "<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"{more}/>", self.ink, round(width));
        }
    }

    pub(crate) fn solid(&mut self, d: &str, s: f64, tx: f64, ty: f64) {
        let d = self.place(d, s, tx, ty, 0.0);
        if !d.is_empty() {
            let _ = write!(self.out, "<path d=\"{d}\" fill=\"{}\" fill-rule=\"evenodd\"/>", self.ink);
        }
    }

    /// Art `a` at `s` times its size around (x, y), its strokes `width` wide, its span on a field
    /// reaching `field` (half-width, half-height) round the same middle; with `flip`, turned to face the
    /// other way, as two wings that face one another do.
    pub(crate) fn art(&mut self, a: &Art, s: f64, x: f64, y: f64, width: f64, field: (f64, f64), flip: bool) {
        let (turn, sx) = (|d: &str| if flip { stretch(d, -1.0, 1.0) } else { d.to_string() }, if flip { -1.0 } else { 1.0 });
        self.stroke(&turn(a.stroke), s, x, y, width, "");
        self.solid(&turn(a.fill), s, x, y);
        if !a.span.is_empty() {
            self.stroke(&stretch(a.span, sx * field.0 / 100.0, field.1 / 100.0), 1.0, x, y, width, "");
        }
    }

    /// A device or a picture as a field holds it, fitted with its shape kept into the box `w` by `h` round
    /// (x, y), its strokes `width` wide, and with `flip` turned to face the other way: a picture is not, as
    /// nothing but a transform could turn it. Whether it drew anything: what is no device and no picture,
    /// a picture's reference among them, draws nothing.
    pub(crate) fn device(&mut self, v: &str, x: f64, y: f64, (w, h): (f64, f64), width: f64, flip: bool) -> bool {
        if let Some(picture) = picture(v) {
            self.paste(picture, x, y, (w, h));
            return true;
        }
        // fitted to the box, or where it has strokes to a box smaller by their width, so that they keep inside it
        let (mut solid, mut strokes) = own::parse(v, w, h);
        if !strokes.is_empty() {
            (solid, strokes) = own::parse(v, w - width, h - width);
        }
        let turn = |d: &str| if flip { stretch(d, -1.0, 1.0) } else { d.to_string() };
        // bevelled, as the arrow is: a sharp corner drawn by hand would reach far past its point, and out of the picture
        self.stroke(&turn(&strokes), 1.0, x, y, width, " stroke-linejoin=\"bevel\"");
        self.solid(&turn(&solid), 1.0, x, y);
        !(solid.is_empty() && strokes.is_empty())
    }

    /// What `picture` has passed, which takes a while on a long one, fitted with its shape kept into the box `w` by `h` round (x, y).
    fn paste(&mut self, picture: &str, x: f64, y: f64, (w, h): (f64, f64)) {
        let (x0, y0, x1, y1) = (x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0);
        self.bb = [self.bb[0].min(x0), self.bb[1].min(y0), self.bb[2].max(x1), self.bb[3].max(y1)];
        let _ = write!(self.out, "<image href=\"{picture}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"xMidYMid meet\"/>", round(x0), round(y0), round(w), round(h));
    }

    /// The image of a unit or a person, if `v` is a picture: over all that is drawn so far, its middle at `x`.
    pub(crate) fn image(&mut self, v: &str, x: f64) {
        if let Some(picture) = picture(v) {
            let (w, h) = fitted(picture);
            self.paste(picture, x, self.bb[1] - 9.0 - h / 2.0, (w, h));
        }
    }

    /// A label on its row, its middle at `y`, as `text` sets it: capitals 20 tall, or with `wrap` in
    /// capitals 11 tall, every label of the mark alike, and on two lines broken where they come out most
    /// even if it is wider than `WRAP`. The two lines of a label stand 13 apart, nearer than one row
    /// stands to the next, so that each label reads as one. A label of more letters than a line has takes as many lines
    /// as it needs: returns how much taller than a row that makes it, as all under it has to go down by so much.
    fn label(&mut self, t: &str, x: f64, y: f64, anchor: f64, wrap: bool) -> f64 {
        let (cap, pitch) = if wrap { (11.0, 13.0) } else { (20.0, 24.0) };
        let lines = lines(t, self.hand, wrap);
        let more = taller(lines.len(), wrap);
        for (k, line) in lines.iter().enumerate() {
            self.text(line, x, y + more / 2.0 + (k as f64 - (lines.len() - 1) as f64 / 2.0) * pitch, cap, anchor);
        }
        more
    }

    /// Lettering in the canvas's hand, capitals `cap` tall with their middle at `y`.
    /// `anchor` -1 ends the text at `x`, 0 centres it on `x`, 1 starts it at `x`.
    pub(crate) fn text(&mut self, t: &str, x: f64, y: f64, cap: f64, anchor: f64) {
        let (run, length) = set(t, self.hand);
        let u = cap / 6.0;
        let left = x - length * u * (1.0 - anchor) / 2.0;
        let mut d = String::new();
        for (glyph, at) in run {
            // a typeface's letter is all paint, out to its own corners; a pen's stroke reaches half its width past its line
            let pad = if let Hand::Pen = self.hand { 0.4 * u } else { 0.0 };
            d += &self.place(glyph, u, left + at * u, y - cap / 2.0, pad);
            d.push(' ');
        }
        let d = d.trim_end();
        if d.is_empty() {
            return;
        }
        if let Hand::Pen = self.hand {
            // bevelled, so that the sharp corners of an N or a W are cut off flat and not drawn out into spikes
            let _ = write!(self.out, "<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\" stroke-linejoin=\"bevel\"/>", self.ink, round(0.8 * u));
        } else {
            let _ = write!(self.out, "<path d=\"{d}\" fill=\"{}\"/>", self.ink);
        }
    }
}

/// A strength as a field holds it, without the word that a chart writes after a count: "100 PERS" is 100.
fn bare(t: &str) -> &str {
    let t = t.trim();
    match t.len().checked_sub(PERS.len()).and_then(|at| t.split_at_checked(at)) {
        Some((count, word)) if word.eq_ignore_ascii_case(PERS) => count.trim_end(),
        _ => t,
    }
}

/// A count as a field holds it, and the mark after it, if any: digits, with commas between thousands if
/// wanted, then a ? for an estimate or a + for at least as many. Anything else, "4 tanks" say, is no count.
fn count_of(t: &str) -> Option<(u64, Option<char>)> {
    let t = bare(t);
    let (t, mark) = t.strip_suffix(['?', '+']).map_or((t, None), |rest| (rest, t.chars().last()));
    let digits: String = t.chars().filter(|&c| c != ',').collect();
    digits.bytes().all(|b| b.is_ascii_digit()).then(|| digits.parse().ok()).flatten().map(|n| (n, mark))
}

/// A number with commas between its thousands, as the examples write them: 1,075.
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// The strength drawn over a mark: a count says what it counts, "531 PERS", and anything else that the
/// field holds is drawn as it is written.
fn strength(count: &str) -> String {
    match count_of(count) {
        Some(_) => format!("{} {PERS}", bare(count)),
        None => count.into(),
    }
}

/// A mark's fill and its ink in `look`, at its standing `rank`, from its fill and its custom colour fields:
/// "none" where it is not filled. `faint` judges the very pair that `render` draws.
fn colours<'a>(look: &Style, rank: usize, fill: &str, colour: &'a str) -> (&'a str, &'a str) {
    let (tones, base) = (look.tones[rank], look.ink);
    // a look in one colour has nothing to tell the standings apart by, so an unfilled mark keeps its ink
    let mono = look.tones.iter().all(|t| *t == look.tones[0]);
    match (fill, hex(colour)) {
        // an outline look fills nothing, so a custom colour is what the mark is drawn in
        ("custom", Some(custom)) if look.outline => ("none", custom),
        _ if look.outline => ("none", tones[2]),
        ("none", _) => ("none", if mono { base } else { tones[2] }),
        ("custom", Some(custom)) => (custom, base),
        ("medium", _) => (tones[1], base),
        ("dark", _) => (tones[2], base),
        _ => (tones[0], base),
    }
}

/// How many identical units a symbol stands for, as its unit's `stack` field says: so many frames are drawn for it.
fn copies(get: &dyn Fn(&str) -> String) -> u64 {
    get("stack").parse().ok().filter(|n| (1..=4).contains(n)).unwrap_or(1)
}

/// How many units there are of each in all: as many as it is stacked, in each of those that the unit above it is stacked.
fn many(units: &[Unit]) -> Vec<u64> {
    let mut many: Vec<u64> = vec![];
    for (i, unit) in units.iter().enumerate() {
        many.push(copies(unit.1).saturating_mul(over(units, i).map_or(1, |p| many[p])));
    }
    many
}

/// A unit's fields with its figures, which it states for one unit, those of `n`: for three, 100 is 300, "3 Leman Russ, axes"
/// is "9 Leman Russ, axes", and a strength in words, "4 tanks", is written after "3" and a multiplication sign.
fn multiplied<'a>(get: &'a dyn Fn(&str) -> String, n: u64) -> impl Fn(&str) -> String + 'a {
    let item = move |item: String| kit_of(&item).pop().map_or(item, |(_, name, held)| format!("{} {name}", thousands(held.saturating_mul(n))));
    move |k: &str| match (k, get(k)) {
        (_, t) if n == 1 || t.trim().is_empty() => t,
        ("count" | "hqcount", t) => match count_of(&t) {
            Some((held, mark)) => format!("{}{}", thousands(held.saturating_mul(n)), mark.map(String::from).unwrap_or_default()),
            None => format!("{n} \u{d7} {}", t.trim()),
        },
        ("wargear" | "hqkit", t) => items(&t).into_iter().map(item).collect::<Vec<_>>().join(", "),
        (_, t) => t,
    }
}

/// Draws the mark described by `get` (field name to value, empty when unset) as a standalone SVG document.
/// An organisational chart's mark leaves out the direction of movement, the location and the time.
pub fn render(get: &dyn Fn(&str) -> String) -> String {
    carry(&multiplied(get, copies(get)), &[]).0
}

/// How the labels of a mark are lettered: as it asks itself, where it names one of its mode's letterings, else as the chart asks.
fn lettered(get: &dyn Fn(&str) -> String) -> Hand {
    let own = kit(&get("mode")).letterings.iter().any(|l| l.0 == get("hand"));
    hand(&|k: &str| get(if k == "lettering" && own { "hand" } else { k }), false)
}

/// The lines that a label is drawn on: one or, small, up to two, if it has no more letters than a line is drawn with. One
/// that has more is broken wherever it was in its field and where a line is full, and a word too long for a line is cut.
fn lines(t: &str, hand: Hand, small: bool) -> Vec<String> {
    let (t, cap, room) = (t.trim(), if small { 11.0 } else { 20.0 }, if small { WRAP } else { MEASURE });
    match t.chars().count() > MAX_TEXT || t.contains('\n') {
        true => broken(t, hand, cap, room),
        _ if small => halve(t, &|line| set(line, hand).1 * cap / 6.0, room),
        _ => vec![t.into()],
    }
}

/// Text on lines no wider than `room` in capitals `cap` tall, broken wherever it was in its field and where a line is full.
/// So much of it that it would be a narrow column has wider lines: a block about twice as wide as it is tall.
/// No line has more letters than one is drawn with: a longer word is cut. One as long as that may be wider than the room.
pub(crate) fn broken(t: &str, hand: Hand, cap: f64, room: f64) -> Vec<String> {
    let t: Vec<char> = t.trim().chars().take(MAX_LABEL).collect();
    let across = |line: &str| set(line, hand).1 * cap / 6.0;
    // measured in parts, as no more than `MAX_TEXT` letters are set at a time; lines stand about 1.25 times their capitals apart
    let room = room.max((2.0 * 1.25 * cap * t.chunks(MAX_TEXT).map(|part| across(&String::from_iter(part))).sum::<f64>()).sqrt());
    let width = |line: &str| if line.chars().count() > MAX_TEXT { f64::MAX } else { across(line) };
    let line = |t: &[char]| {
        let words: Vec<String> = t.split(|c| c.is_whitespace()).flat_map(|word| word.chunks(MAX_TEXT)).map(String::from_iter).collect();
        wrap(&words.join(" "), &width, room)
    };
    t.split(|c| *c == '\n').flat_map(line).collect()
}

/// How much taller than a row of labels one of so many `lines` is: a row has room for one, or for two small ones. One that
/// is taller has some clear ground as well, so that two of them one under another read as two.
fn taller(lines: usize, small: bool) -> f64 {
    let (row, pitch) = if small { (2, 13.0) } else { (1, 24.0) };
    if lines > row { (lines - row) as f64 * pitch + 8.0 } else { 0.0 }
}

/// The fields that are the labels of a unit, which take up to `MAX_LABEL` letters each.
const LABELS: [&str; 9] = ["sighted", "location", "wargear", "name", "commander", "notes", "throng", "motto", "deeds"];

/// Whether a chart's labels, the fields `labels`, have more letters in all than those of `MAX_UNITS` units with a line in
/// each: a picture of some 270 MB. A link is not to be trusted, and five times that is more than a browser gives a page.
pub(crate) fn crowded(units: &[Unit], labels: &[&str]) -> bool {
    let letters = |u: &Unit| labels.iter().map(|k| u.1(k).trim().chars().take(MAX_LABEL).count()).sum::<usize>();
    let most = MAX_UNITS * LABELS.len() * MAX_TEXT;
    // those that an image replaces are not drawn, but to tell takes a look through each image, so only once it matters
    units.iter().map(letters).sum::<usize>() > most && units.iter().filter(|u| instead(u.1).is_none()).map(letters).sum::<usize>() > most
}

/// The labels a display leaves in of those with these keys.
fn labelled(get: &dyn Fn(&str) -> String, keys: &[&'static str]) -> Vec<(usize, String)> {
    let display = get("display");
    let hidden = HIDDEN.iter().find(|h| h.0 == display).map_or(&[][..], |h| h.1);
    keys.iter().enumerate().filter(|k| get("labels") == "1" && !hidden.contains(k.1)).map(|(i, k)| (i, get(k))).collect()
}

/// How much of its size an individual's symbol keeps in the symbol of its unit.
const SMALL: f64 = 0.5;

/// An individual as the symbol of its unit carries it, its left at `x` and its top at `y`: its symbol, small, and
/// beside it its labels, as large as its unit's, a row each, the name first. Returns the drawing, its box, as left,
/// top, right and bottom, and the middle of its frame's left side, where the line from its unit ends.
fn individual(get: &dyn Fn(&str) -> String, x: f64, y: f64) -> (String, [f64; 4], (f64, f64)) {
    let symbol = render(&|k: &str| if k == "labels" { String::new() } else { get(k) });
    let replaced = instead(get);
    let get = &visible(get, replaced.is_some());
    let ([left, top, w, h], colour, hand) = (viewbox(&symbol).map(|v| v * SMALL), get("colour"), lettered(get));
    let labels = labelled(get, &["name", "notes", "wargear", "commander", "throng", "location", "sighted", "motto", "deeds"]);
    let labels: Vec<String> = labels.into_iter().map(|l| l.1).filter(|t| !set(t, hand).0.is_empty()).collect();
    let small = get("wrap") == "1";
    let rows = labels.len() as f64 * 28.0 + labels.iter().map(|l| taller(lines(l, hand, small).len(), small)).sum::<f64>();
    let high = h.max(rows);
    let (dx, dy, frame) = (x - left, y + (high - h) / 2.0 - top, frame_of(get).0);
    let pts = replaced.map_or_else(|| points(frame.d), |image| corners(image.1));
    let (middle, across) = (100.0 + frame.dy, pts.into_iter().map(|(x, y)| (y, x)).collect::<Vec<_>>());
    let out = format!("<g transform=\"translate({},{}) scale({SMALL})\">{}</g>", round(dx), round(dy), content(&symbol));
    let mut c = Canvas { out, bb: [x, y, x + w, y + high], ink: colours(style(get), frame_of(get).1, &get("fill"), &colour).1, hand, dry: false };
    let mut row = y + (high - rows) / 2.0 + 14.0;
    for label in &labels {
        row += 28.0 + c.label(label, x + w + 6.0, row, 1.0, small);
    }
    (c.out, c.bb, (dx + span(&across, middle).0 * SMALL, dy + middle * SMALL))
}

/// What a picture of `render` or `chart` holds, its title first.
fn content(svg: &str) -> &str {
    &svg[svg.find('>').map_or(0, |at| at + 1)..svg.len() - "</svg>".len()]
}

/// `render`'s mark with the individuals in the unit drawn in it, one under another on the right, each on a dashed line
/// from the unit's frame; the box of each, as left, top, width and height; and the foot of the frame, where the lines to the
/// units under it start.
fn carry(unit: &dyn Fn(&str) -> String, individuals: &[&dyn Fn(&str) -> String]) -> (String, Vec<[f64; 4]>, f64) {
    let replaced = instead(unit);
    let get = &visible(unit, replaced.is_some());
    let kit = kit(&get("mode"));
    let still = STILL.contains(&get("display").as_str());
    let find = |table: &'static [Art], key: &str| {
        let v = get(key);
        table.iter().find(|a| a.id == v)
    };
    let on = |key: &str| get(key) == "1";

    let (frame, rank) = frame_of(get);
    let look = style(get);
    let tones = look.tones[rank];
    let (colour, colour2, chargecolour) = (get("colour"), get("colour2"), get("chargecolour"));
    let (fill, ink) = colours(look, rank, &get("fill"), &colour);

    let pts = replaced.as_ref().map_or_else(|| points(frame.d), |image| corners(image.1));
    let (mut fx0, mut fy0, mut fx1, mut fy1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(x, y) in &pts {
        (fx0, fy0, fx1, fy1) = (fx0.min(x), fy0.min(y), fx1.max(x), fy1.max(y));
    }
    let (cx, cy) = (100.0, 100.0 + frame.dy);
    let status = get("status");
    let mut c = Canvas { out: String::new(), bb: [fx0, fy0, fx1, fy1], ink, hand: lettered(get), dry: false };

    // The frame, with any stacked copies stepping away behind it.
    let stack = copies(get) as usize;
    let dash = if status == "expected" { dashes(&pts) } else { String::new() };
    // Its livery: the part of the field a division marks out in the second colour, the standing's dark
    // tone where none is given, and hatching over that part, or over the whole field where there is no
    // division. With either, the fill and the outline are drawn apart, the livery between them.
    let (wide, cut) = match get("rim").as_str() {
        _ if replaced.is_some() => (0.0, 0.0),
        "heavy" => (8.0, 0.0),
        // as a double line between units is drawn: wide, then cut down its middle in the fill's colour
        "double" => (11.0, 4.0),
        _ => (5.0, 0.0),
    };
    let field = rings(frame.d);
    let parts: Vec<Vec<(f64, f64)>> = division(&get("livery"), [fx0, fy0, fx1, fy1])
        .iter()
        .flat_map(|planes| field.iter().map(move |r| planes.iter().fold(r.clone(), |r, &(o, n)| clip(&r, o, n))))
        .filter(|p| p.len() > 2)
        .collect();
    let slant = std::f64::consts::FRAC_1_SQRT_2;
    let ways: &[(f64, f64)] = match get("hatch").as_str() {
        "diagonal" => &[(slant, slant)],
        "crossed" => &[(slant, slant), (slant, -slant)],
        "upright" => &[(0.0, 1.0)],
        _ => &[],
    };
    let hatch: String = ways.iter().map(|&way| hatching(if parts.is_empty() { &field } else { &parts }, way, 8.0)).collect();
    let parted: String = parts.iter().map(|p| p.iter().enumerate().map(|(i, q)| format!("{}{},{} ", if i == 0 { 'M' } else { 'L' }, round(q.0), round(q.1))).collect::<String>() + "Z ").collect();
    let second = hex(&colour2).unwrap_or(tones[2]);
    for k in (0..stack).rev() {
        let at = k as f64 * 9.0;
        if let Some((image, _)) = &replaced {
            // the copies behind an image are blank sheets, of which only the edges are drawn: an image can have a clear ground
            let p = |x: f64, y: f64| format!("{},{}", round(x + at), round(y + at));
            let _ = match k {
                0 => write!(c.out, "{image}"),
                _ => write!(c.out, "<path d=\"M{} L{} L{} L{} L{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"5\"/>", p(fx1 - 9.0, fy0), p(fx1, fy0), p(fx1, fy1), p(fx0, fy1), p(fx0, fy1 - 9.0), look.paper, look.ink),
            };
            continue;
        }
        // a frame cut with gaps, as the spirits' is, has no closed outline to fill, so it is filled across them
        if !frame.d.contains('Z') {
            let whole = c.place(&format!("{} Z", frame.d.replace(" M", " L")), 1.0, at, at, 0.0);
            let _ = write!(c.out, "<path d=\"{whole}\" fill=\"{fill}\"/>");
        }
        let d = c.place(frame.d, 1.0, at, at, wide / 2.0);
        // the copies behind an unfilled mark show through it, so only the front one wears the livery
        let dressed = k == 0 || fill != "none";
        if (parted.is_empty() && hatch.is_empty()) || !dressed {
            let _ = write!(c.out, "<path d=\"{d}\" fill=\"{fill}\" stroke=\"{ink}\" stroke-width=\"{}\"{dash}/>", round(wide));
        } else {
            if frame.d.contains('Z') {
                let _ = write!(c.out, "<path d=\"{d}\" fill=\"{fill}\"/>");
            }
            let parted = c.place(&parted, 1.0, at, at, 0.0);
            if !parted.is_empty() {
                let _ = write!(c.out, "<path d=\"{parted}\" fill=\"{second}\"/>");
            }
            let hatch = c.place(&hatch, 1.0, at, at, 0.0);
            if !hatch.is_empty() {
                let _ = write!(c.out, "<path d=\"{hatch}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"1.5\"/>");
            }
            let _ = write!(c.out, "<path d=\"{d}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"{}\"{dash}/>", round(wide));
        }
        if cut > 0.0 {
            let inner = if fill == "none" { look.paper } else { fill };
            let _ = write!(c.out, "<path d=\"{d}\" fill=\"none\" stroke=\"{inner}\" stroke-width=\"{cut}\"{dash}/>");
        }
    }
    let far = (stack - 1) as f64 * 9.0;
    for (x, y) in tips(&pts, wide) {
        c.bb = [c.bb[0].min(x), c.bb[1].min(y), c.bb[2].max(x + far), c.bb[3].max(y + far)];
    }

    // Inside the frame, in the charge's own colour if it has one: an inscription takes the place of the
    // icon, and of its own device (its emblem) as well, which takes the icon's place in the icon's box. An
    // emblem that draws nothing leaves the icon. All that stands on the paper keeps the mark's ink, or a
    // light charge on a dark field would vanish from white paper around it.
    c.ink = hex(&chargecolour).filter(|_| get("charge") == "custom").unwrap_or(ink);
    let inscription = get("inscription");
    let (run, length) = set(&inscription, c.hand);
    let mirror = on("mirror");
    if !run.is_empty() {
        // as tall as fits a line 66 wide, and no taller than 26
        c.text(&inscription, cx, cy, (6.0 * 66.0 / length).min(26.0), 0.0);
    } else if !c.device(&get("emblem"), cx, cy, (72.0, 48.0), 4.5, mirror) {
        if let Some(a) = find(kit.icons, "icon") {
            c.art(a, 1.0, cx, cy, 4.5, (frame.bx, frame.by), mirror);
        }
    }
    if let Some(a) = find(kit.mod1, "mod1") {
        c.art(a, 1.0, cx, cy - 34.0, 3.5, (0.0, 0.0), false);
    }
    if let Some(a) = find(kit.mod2, "mod2") {
        c.art(a, 1.0, cx, cy + 34.0, 3.5, (0.0, 0.0), false);
    }
    // text in a slot no mark is picked for, fitted to the mark's box, 32 by 14, as the inscription is to its line
    for (table, key, tag, dy) in [(kit.mod1, "mod1", "tag1", -34.0), (kit.mod2, "mod2", "tag2", 34.0)] {
        let (text, length) = (get(tag), set(&get(tag), c.hand).1);
        if find(table, key).is_none() && length > 0.0 {
            c.text(&text, cx, cy + dy, (6.0 * 32.0 / length).min(14.0), 0.0);
        }
    }
    c.ink = ink;

    // Above the frame, each thing stacking on the last: size marks, warband bracket, feint chevron, head count.
    let mut top = fy0;
    let mut half = 0.0;
    let size = get("size");
    let (sizetext, length) = (get("sizetext"), set(&get("sizetext"), c.hand).1);
    if length > 0.0 {
        // an echelon written out, in the place of its marks: as tall as a label, and no wider than the frame
        let cap = (6.0 * (fx1 - fx0) / length).min(20.0);
        let y = top - 9.0 - cap / 2.0;
        c.text(&sizetext, cx, y, cap, 0.0);
        half = length * cap / 12.0;
        top = y - cap / 2.0;
    } else if let Some(&(_, _, kind, n)) = kit.sizes.iter().find(|s| s.0 == size) {
        let (shape, step, w, h) = match kind {
            'b' => ("M0,12 L0,-12", 14.0, 5.0, 24.0),
            'x' => ("M-11,11 L11,-11 M11,11 L-11,-11", 28.0, 27.0, 22.0),
            'd' => (DOT, 22.0, 16.0, 16.0),
            // a ring struck through, the team or crew of NATO marks
            'c' => (RING, 0.0, 26.0, 26.0),
            _ => ("M0,-9 L9,0 L0,9 L-9,0 Z", 24.0, 18.0, 18.0),
        };
        let y = top - 9.0 - h / 2.0;
        for i in 0..n {
            let x = cx + (i as f64 - (n - 1) as f64 / 2.0) * step;
            match kind {
                'p' | 'd' => c.solid(shape, 1.0, x, y),
                'o' => c.stroke(shape, 1.0, x, y, 4.0, ""),
                'c' => c.stroke(shape, 1.0, x, y, 3.5, ""),
                _ => c.stroke(shape, 1.0, x, y, 5.0, ""),
            }
        }
        half = ((n - 1) as f64 * step + w) / 2.0;
        top = y - h / 2.0;
    }
    // its honours, a row of up to ten over the size marks, of the kind it names or its mode's first, set
    // twice as far off them as they stand off the frame, so that the two read as rows of their own and no
    // honour joins the bar under it into one sign
    let pips = honours(get);
    if let Some(a) = find(kit.pips, "pip").or(kit.pips.first()).filter(|_| pips > 0) {
        let y = top - if top < fy0 { HONOURS } else { 9.0 } - 7.0;
        for i in 0..pips {
            c.art(a, 1.0, cx + (i as f64 - (pips - 1) as f64 / 2.0) * 15.0, y, 0.0, (0.0, 0.0), false);
        }
        half = f64::max(half, ((pips - 1) as f64 * 15.0 + 13.0) / 2.0);
        top = y - 7.0;
    }
    if on("warband") {
        let w = (half + 12.0).max(38.0);
        let y = top.min(fy0 - 22.0) - 10.0;
        let (left, right) = (span(&pts, cx - w).0, span(&pts, cx + w).0);
        c.stroke(&format!("M{},{left} L{},{y} L{},{y} L{},{right}", cx - w, cx - w, cx + w, cx + w), 1.0, 0.0, 0.0, 5.0, "");
        top = y - 2.5;
    }
    if on("feint") {
        let (w, y) = ((fx1 - fx0) * 0.45, top - 7.0);
        // an odd number of dashes, stretched to fit: the peak is solid and both ends finish on a whole dash
        let length = 2.0 * w.hypot(30.0);
        let n = (((length + 6.0) / 15.0 - 1.0) / 2.0).round().max(1.0) * 2.0 + 1.0;
        let k = length / (15.0 * n - 6.0);
        let dashes = format!(" stroke-dasharray=\"{} {}\"", round(9.0 * k), round(6.0 * k));
        c.stroke(&format!("M{},{y} L{cx},{} L{},{y}", cx - w, y - 30.0, cx + w), 1.0, 0.0, 0.0, 4.0, &dashes);
        top = y - 32.0;
    }
    if on("labels") {
        c.text(&strength(&get("count")), cx, top - 20.0, 20.0, 0.0);
    }

    // Below the frame: the commander's banner pole, and the direction of march from its foot. The foot
    // hangs lower than the arrow is long (50 + 16), so no bearing can swing the arrow back into a frame.
    let low = fy1 + (stack - 1) as f64 * 9.0 + 72.0;
    let mut root = (cx, span(&pts, cx).1);
    if on("command") {
        // the pole stands on the lowest corner of the frame, the leftmost if there are several
        root = pts.iter().fold((f64::MAX, f64::MIN), |b, p| if p.1 > b.1 || (p.1 == b.1 && p.0 < b.0) { *p } else { b });
        c.stroke(&format!("M{},{} L{},{low}", root.0, root.1, root.0), 1.0, 0.0, 0.0, 5.0, "");
    }
    let march = get("direction").trim().parse::<f64>().ok().filter(|d| d.is_finite() && !still);
    if let Some(deg) = march {
        let (sin, cos) = deg.to_radians().sin_cos();
        let (x1, y1) = (root.0 + 50.0 * sin, low - 50.0 * cos);
        // a cut corner at the foot: a mitred one would spike out past the edge of the picture
        c.stroke(&format!("M{},{} L{},{low} L{x1},{y1}", root.0, root.1, root.0), 1.0, 0.0, 0.0, 5.0, " stroke-linejoin=\"bevel\"");
        let head = format!(
            "M{},{} L{},{} L{},{} Z",
            x1 + 16.0 * sin, y1 - 16.0 * cos, x1 + 9.0 * cos, y1 + 9.0 * sin, x1 - 9.0 * cos, y1 - 9.0 * sin
        );
        c.solid(&head, 1.0, 0.0, 0.0);
    }

    if status == "bloodied" || status == "destroyed" {
        c.stroke(&format!("M{},{} L{},{}", fx0 - 8.0, fy1 + 8.0, fx1 + 8.0, fy0 - 8.0), 1.0, 0.0, 0.0, 5.0, "");
    }
    if status == "destroyed" {
        c.stroke(&format!("M{},{} L{},{}", fx0 - 8.0, fy0 - 8.0, fx1 + 8.0, fy1 + 8.0), 1.0, 0.0, 0.0, 5.0, "");
    }

    // Four rows either side, each field always in the same place, and on the right two more under them for
    // the motto and the deeds: the ground there is clear of the pole, the stacked copies and every bearing
    // of the arrow. A display may leave some out. The reinforced mark is a choice rather than a label, so it
    // stays when the labels are switched off. A label that takes more lines than its row has room for pushes those under it
    // down: past the frame's foot, where the arrow can be, so all of that side then stand clear of it.
    let row = |i: usize| (fy0 + fy1) / 2.0 + (i as f64 - 1.5) * 28.0;
    let wrap = get("wrap") == "1";
    let (lefts, rights) = (labelled(get, &["sighted", "location", "wargear", "name"]), labelled(get, &["commander", "notes", "throng", "motto", "deeds"]));
    let long = |side: &[(usize, String)]| side.iter().any(|l| taller(lines(&l.1, c.hand, wrap).len(), wrap) > 0.0);
    let (left, right) = (fx0 - 12.0, fx1 + (stack - 1) as f64 * 9.0 + 12.0);
    let left = if march.is_some() && long(&lefts) { left.min(root.0 - 72.0) } else { left };
    let right = if march.is_some() && long(&rights) { right.max(root.0 + 72.0) } else { right };
    let adjust = get("adjust");
    c.text(ADJUST.iter().find(|a| a.0 == adjust).map_or("", |a| a.2), right, row(0), 20.0, 1.0);
    // the last row drawn on the right, the (+) mark's counted whether it is drawn or not
    let (mut last, mut down) = (0, 0.0);
    for (i, label) in lefts {
        down += c.label(&label, left, row(i) + down, -1.0, wrap);
    }
    down = 0.0;
    for (i, label) in rights {
        down += c.label(&label, right, row(i + 1) + down, 1.0, wrap);
        if !set(&label, c.hand).0.is_empty() {
            last = i + 1;
        }
    }
    let row = |i: usize| row(i) + down;
    // Its badge, the regiment's that all its units wear, on the two rows straight under the last on the right
    // that is drawn, or under the (+) row, beside the frame's middle, where none is: ground as clear as theirs,
    // and close to its own frame. In the mark's ink, as all that stands on the paper is.
    if c.device(&get("badge"), right + 24.0, (row(last + 1) + row(last + 2)) / 2.0, (48.0, 48.0), 3.0, false) {
        last += 2;
    }
    // the individuals in it under all of those, and clear of the arrow, which can reach past a narrow frame down there; and
    // below the frame, so that the line to each shows: from the frame's foot, near its right corner, down and then across
    let (left, mut foot, mut boxes) = (right.max(root.0 + 72.0), (row(last) + 10.0).max(fy1 + far), vec![]);
    let (badge, from) = (get("badge"), (fx1 + far - 7.0, span(&pts, fx1 - 7.0).1 + far + wide / 2.0));
    for person in individuals {
        // a badge that its unit wears stands above it already
        let own = |k: &str| Some(person(k)).filter(|v| k != "badge" || *v != badge).unwrap_or_default();
        let (drawing, [x0, y0, x1, y1], to) = individual(&own, left, foot + 12.0);
        // in shorter dashes than the lines to attached units, its end under the individual's outline
        // shortcut: an arrow to the east from a narrow frame crosses it, until the line is led round the arrow
        c.ink = look.line;
        c.stroke(&format!("M{},{} L{},{} L{},{}", from.0, from.1, from.0, to.1, to.0, to.1), 1.0, 0.0, 0.0, 4.0, " stroke-dasharray=\"10 6\"");
        c.ink = ink;
        c.out += &drawing;
        c.bb = [c.bb[0], c.bb[1], c.bb[2].max(x1), c.bb[3].max(y1)];
        boxes.push([x0, y0, x1 - x0, y1 - y0]);
        foot = y1;
    }
    c.image(&get("image"), cx);

    let [x0, y0, x1, y1] = c.bb;
    let (w, h, k) = (x1 - x0 + 8.0, y1 - y0 + 8.0, scale(get));
    (document([x0 - 4.0, y0 - 4.0, w, h], k, &esc(&describe(unit)), &c.out), boxes, span(&pts, cx).1)
}

/// An SVG document: the box it shows, how many times that its size in pixels is, its title as markup, and what it draws.
pub(crate) fn document([x, y, w, h]: [f64; 4], k: f64, title: &str, body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{}\" height=\"{}\" stroke-linejoin=\"miter\" stroke-miterlimit=\"4\"><title>{title}</title>{body}</svg>",
        round(x), round(y), round(w), round(h), (w * k).round(), (h * k).round()
    )
}

/// The export size asked for, as a factor: 100 percent unless the field says otherwise.
pub(crate) fn scale(get: &dyn Fn(&str) -> String) -> f64 {
    get("scale").trim().parse::<f64>().ok().filter(|v| v.is_finite()).unwrap_or(100.0).clamp(10.0, 800.0) / 100.0
}

// An order-of-battle chart is a list of units, each with its depth below its top unit and each ahead
// of the units under it: the order they are read in, and the order a link keeps them in. The first is a
// top unit, and there may be more of them, each with all under it a command of its own.

/// A unit to draw: its depth, and its fields as `render` reads them.
pub type Unit<'a> = (usize, &'a dyn Fn(&str) -> String);

/// Clear ground kept between neighbouring marks of a chart, and between one row and the next.
const GAP: f64 = 40.0;
pub(crate) const DROP: f64 = 60.0;
/// And between one top unit, with all that is under it, and the next, so that each command reads as one.
const APART: f64 = 120.0;

/// The most units a chart holds. A link is not to be trusted: a hundred thousand empty units in one
/// kept a browser busy for over a minute. Long before this many, a chart is too wide to read.
pub const MAX_UNITS: usize = 500;

/// The unit that unit `i` is under: the nearest one ahead of it that stands higher.
pub fn over<T>(units: &[(usize, T)], i: usize) -> Option<usize> {
    (0..i).rev().find(|&p| units[p].0 < units[i].0)
}

/// Where the branch of unit `at` ends: all under it follows it, up to the next unit that is no deeper.
pub fn branch<T>(units: &[(usize, T)], at: usize) -> usize {
    (at + 1..units.len()).find(|&j| units[j].0 <= units[at].0).unwrap_or(units.len())
}

/// The units under unit `i`: those one step deeper, up to the end of its branch.
pub(crate) fn under<T>(units: &[(usize, T)], i: usize) -> impl Iterator<Item = usize> + '_ {
    let depth = units[i].0;
    (i + 1..units.len()).take_while(move |&j| units[j].0 > depth).filter(move |&j| units[j].0 == depth + 1)
}

/// Whether the units under unit `i` stand in a stack: two or more, none of them with units under it,
/// and `i` not a top unit.
fn stacked<T>(units: &[(usize, T)], i: usize) -> bool {
    let end = branch(units, i);
    units[i].0 > 0 && end - i > 2 && (i + 1..end).all(|j| units[j].0 == units[i].0 + 1)
}

/// How far a stack may hang below all else in its chart, in marks of its own, before it is wrapped into
/// one more column. A little room past the rest is no matter: a battalion's stacks of platoons hang a
/// row below the stack of its headquarters' staff.
const BALANCE: f64 = 3.0;

/// Where each mark of a chart stands: takes every unit's depth and the viewBox of its mark, and the number
/// of columns the units under it are to stand in, 0 for side by side, and returns how far to move each mark
/// from where it was drawn, for a mark hung in a column where the column's line runs down, and the row it
/// is in. Each depth is a row, hung DROP below the lowest mark of the row above. Units side by side each
/// have all that is under them in ground of their own, and the unit above stands midway over the first and
/// the last of them. Top units stand side by side, `APART`, and all of one depth are in one row whichever they
/// are under. Units in columns stand under their unit, the first column the longest, each DROP below
/// the last and all that is under it, and the line to them runs down each column's left, GAP / 2 clear of
/// its widest and GAP of a line further in. A column of units with units under them stands to the right of
/// a line straight down from their unit, and each starts rows of its own for all that is under it. No
/// unit's ground is shared, so no two marks can meet.
pub(crate) fn layout(units: &[(usize, [f64; 4])], columns: &[usize]) -> Vec<(f64, f64, Option<f64>, (usize, usize))> {
    let n = units.len();
    let up: Vec<Option<usize>> = (0..n).map(|i| over(units, i)).collect();
    // where the rows under each unit are counted from: a unit, and how many rows below that one this unit stands
    let mut base = vec![(0, 0); n];
    for i in 0..n {
        if let Some(p) = up[i] {
            base[i] = if columns[p] > 0 { (i, 0) } else { (base[p].0, base[p].1 + 1) };
        }
    }
    let row = |i: usize| up[i].map_or((0, 0), |p| (base[p].0, base[p].1 + 1));
    // the highest top and the lowest foot in each row, then how far below the unit it is counted from it hangs
    let mut rows = vec![Vec::<(f64, f64)>::new(); n];
    for i in 0..n {
        let [_, top, _, high] = units[i].1;
        for (from, k) in [row(i), base[i]] {
            if rows[from].len() == k {
                rows[from].push((f64::MAX, f64::MIN));
            }
            rows[from][k] = (rows[from][k].0.min(top), rows[from][k].1.max(top + high));
        }
    }
    let hang = |rows: &Vec<(f64, f64)>| rows.windows(2).fold(vec![0.0], |mut y, w| { y.push(y[y.len() - 1] + w[0].1 + DROP - w[1].0); y });
    let drops: Vec<Vec<f64>> = rows.iter().map(hang).collect();
    // how far each unit, with all that is under it, reaches left and right of the middle of its frame
    let mut reach: Vec<(f64, f64)> = units.iter().map(|u| (100.0 - u.1[0], u.1[0] + u.1[2] - 100.0)).collect();
    // where each unit stands, measured from the first unit of its group, and from the first unit under it;
    // how far below its row it hangs in a column, and how far left of its frame the column's line runs;
    // and how low it reaches with all whose rows are counted from it
    let (mut x, mut mid, mut dy, mut spine, mut foot) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![None; n], vec![f64::MIN; n]);
    // from the last unit back, so that all under a unit is settled before the unit itself
    for i in (0..n).rev() {
        let (under, (from, k)) = (under(units, i).collect::<Vec<usize>>(), base[i]);
        foot[from] = foot[from].max(drops[from][k] + units[i].1[1] + units[i].1[3]);
        let Some(&last) = under.last() else { continue };
        if columns[i] > 0 {
            // each column clear of the last by GAP, its line midway between them
            let (mut at, mut right, mut first) = (0.0, None, 0.0);
            for column in under.chunks(under.len().div_ceil(columns[i])) {
                let s = column.iter().map(|&j| if columns[j] > 0 { reach[j].0 + GAP / 2.0 } else { reach[j].0 }).fold(0.0, f64::max) + GAP / 2.0;
                match right {
                    Some(r) => at += r + GAP / 2.0 + s,
                    None => first = s,
                }
                x[column[0]] = at;
                for w in column.windows(2) {
                    (x[w[1]], dy[w[1]], spine[w[1]]) = (at, dy[w[0]] + foot[w[0]] + DROP - units[w[1]].1[1], Some(s));
                }
                right = Some(column.iter().map(|&j| reach[j].1).fold(0.0, f64::max));
                let end = column[column.len() - 1];
                foot[from] = foot[from].max(drops[from][k + 1] + dy[end] + foot[end]);
            }
            // to the right of the line down from the unit if any of them has units under it, else centred under the unit
            if branch(units, i) > i + 1 + under.len() {
                (mid[i], spine[under[0]]) = (-first, Some(first));
            } else {
                mid[i] = at / 2.0;
            }
            reach[i] = (reach[i].0.max(mid[i] + first), reach[i].1.max(at - mid[i] + right.unwrap_or(0.0)));
        } else {
            for w in under.windows(2) {
                x[w[1]] = x[w[0]] + reach[w[0]].1 + GAP + reach[w[1]].0;
            }
            mid[i] = x[last] / 2.0;
            reach[i] = (reach[i].0.max(mid[i] + reach[i + 1].0), reach[i].1.max(mid[i] + reach[last].1));
        }
    }
    for w in (0..n).filter(|&i| up[i].is_none()).collect::<Vec<_>>().windows(2) {
        x[w[1]] = x[w[0]] + reach[w[0]].1 + APART + reach[w[1]].0;
    }
    let mut y = vec![0.0; n];
    for i in 1..n {
        let (Some(p), (from, k)) = (up[i], row(i)) else { continue };
        x[i] += x[p] - mid[p];
        y[i] = y[from] + drops[from][k] + dy[i];
    }
    (0..n).map(|i| (x[i], y[i], spine[i].map(|s| x[i] + 100.0 - s), row(i))).collect()
}

/// A chart in words, e.g. "Dwarf, Lord / General, XX Army / Throng: order of battle, 15 units", or with
/// the chart's title in place of the top unit. A symbol that stands for several units counts them all.
pub fn describe_chart(units: &[Unit]) -> String {
    let title: String = units[0].1("title").trim().chars().take(MAX_TEXT).collect();
    let name = match units.iter().filter(|u| u.0 == 0).count() - 1 {
        _ if !title.is_empty() => title,
        0 => describe(units[0].1),
        more => format!("{} and {more} more", describe(units[0].1)),
    };
    // each view of a chart is saved under a name of its own
    let view = match units[0].1("view") {
        view if view == VIEWS[0].0 => "deployment",
        view if view == VIEWS[1].0 => "order of battle and deployment",
        _ => "order of battle",
    };
    let many = many(units);
    let n = (0..units.len()).filter(|&i| !embedded(units, i)).map(|i| units[i].1("many").parse().unwrap_or(many[i])).fold(0, u64::saturating_add);
    format!("{name}: {view}, {n} {}", if n == 1 { "unit" } else { "units" })
}

/// The box a picture of `render` or `chart` is drawn in: its left, top, width and height.
pub(crate) fn viewbox(svg: &str) -> [f64; 4] {
    let mut b = [0.0; 4];
    for (v, n) in b.iter_mut().zip(svg.split("viewBox=\"").nth(1).unwrap_or("").split(['"', ' '])) {
        *v = n.parse().unwrap_or(0.0);
    }
    b
}

/// A picture of `render` or `chart` as it is saved: laid on the paper of its look. The page shows the
/// paper behind the picture instead, where the chart's targets lie between the two.
pub fn dress(svg: &str, get: &dyn Fn(&str) -> String) -> String {
    let Some(at) = svg.find("</title>") else { return svg.to_string() };
    // The paper reaches 10 past each edge. The picture's size in pixels is rounded, so its drawing falls a
    // sliver short of one pair of edges, up to half a pixel: 5 across at the smallest export size.
    let [x, y, w, h] = viewbox(svg);
    let (x0, y0, x1, y1, at) = (round(x - 10.0), round(y - 10.0), round(x + w + 10.0), round(y + h + 10.0), at + "</title>".len());
    format!("{}<path d=\"M{x0},{y0} L{x1},{y0} L{x1},{y1} L{x0},{y1} Z\" fill=\"{}\"/>{}", &svg[..at], paper(get), &svg[at..])
}

/// Two charts, pictures of `chart` or of `dress`, side by side in one picture to be saved, each under its name, lettered in
/// the look `get`.
pub fn pair(charts: [&str; 2], names: [&str; 2], get: &dyn Fn(&str) -> String) -> String {
    let (boxes, k, mut left) = (charts.map(viewbox), scale(get), 0.0);
    let mut c = Canvas { out: String::new(), bb: [0.0; 4], ink: style(get).ink, hand: hand(get, true), dry: false };
    for ((svg, name), [x, y, w, _]) in charts.iter().zip(names).zip(boxes) {
        // a chart narrower than its name has the room of that
        let room = w.max(set(name, c.hand).1 * 6.0 + 40.0);
        c.text(name, left + room / 2.0, 40.0, 36.0, 0.0);
        let _ = write!(c.out, "<g transform=\"translate({},{})\">{}</g>", round(left + (room - w) / 2.0 - x), round(100.0 - y), content(svg));
        left += room + APART;
    }
    let (w, h) = (left - APART, 100.0 + boxes[0][3].max(boxes[1][3]));
    let title = charts[0].split("<title>").nth(1).and_then(|t| t.split("</title>").next()).unwrap_or("");
    document([0.0, 0.0, w, h], k, title, &c.out)
}

/// Two charts compared, in one picture to be saved: the rows of `compare` under the `names` of the forces, what is compared
/// down the middle and each force on the side of its chart, and under them the charts, pictures of `dress` both. These may be
/// of different looks, so the sheet they lie on is plain.
pub fn facing(charts: [&str; 2], names: [&str; 2], rows: &[(&str, [String; 2])]) -> String {
    let plain = |k: &str| if k == "lettering" { LETTERINGS[0].0.to_string() } else { String::new() };
    let mut c = Canvas { out: String::new(), bb: [0.0; 4], ink: style(&plain).ink, hand: hand(&plain, false), dry: false };
    // a line has no more letters than `text` draws
    let lines = |t: &str| wrap(t, &|line| line.chars().count() as f64, MAX_TEXT as f64);
    let half = rows.iter().map(|r| set(r.0, c.hand).1 * 28.0 / 12.0).fold(0.0, f64::max) + 60.0;
    let mut y = 0.0;
    for (what, cells, cap) in std::iter::once(("", names, 40.0)).chain(rows.iter().map(|r| (r.0, r.1.each_ref().map(String::as_str), 28.0))) {
        let cells = cells.map(lines);
        c.text(what, 0.0, y, cap, 0.0);
        for (side, cell) in [-1.0, 1.0].into_iter().zip(&cells) {
            for (k, line) in cell.iter().enumerate() {
                c.text(line, side * half, y + k as f64 * cap * 1.5, cap, side);
            }
        }
        y += cells.iter().map(Vec::len).fold(1, usize::max) as f64 * cap * 1.5 + 20.0;
    }
    let below = pair(charts, names, &plain);
    let ([_, _, w, h], [x0, y0, x1, _]) = (viewbox(&below), c.bb);
    let (left, right) = (x0.min(-w / 2.0) - 40.0, x1.max(w / 2.0) + 40.0);
    let (top, bottom) = (y0 - 40.0, y + h + 40.0);
    let _ = write!(c.out, "<g transform=\"translate({},{})\">{}</g>", round(-w / 2.0), round(y), content(&below));
    let title = format!("{} and {}: comparison of forces", esc(names[0]), esc(names[1]));
    dress(&document([left, top, right - left, bottom - top], 1.0, &title, &c.out), &plain)
}

/// Joining lines `d` in `colour`, drawn after `pattern`. A double rule is the line drawn wide and cut
/// down its middle in the colour of the `paper`; barbed wire is the line with a cross every 18 along it.
/// The patterns are counted from where each line starts, so lines that lie on one another stay in step.
pub(crate) fn wire(d: &str, colour: &str, pattern: &str, paper: &str) -> String {
    let path = |d: &str, width: f64, colour: &str, more: &str| format!("<path d=\"{d}\" fill=\"none\" stroke=\"{colour}\" stroke-width=\"{width}\"{more}/>");
    match pattern {
        "dashed" => path(d, 4.0, colour, " stroke-dasharray=\"14 8\""),
        "dotted" => path(d, 5.0, colour, " stroke-dasharray=\"0.01 10\" stroke-linecap=\"round\""),
        "chain" => path(d, 4.0, colour, " stroke-dasharray=\"16 5 3 5\""),
        "double" => path(d, 11.0, colour, "") + &path(d, 4.0, paper, ""),
        // wide enough to hide a dotted line, and the broad one a double rule: the patterns of lines to units not a unit's own
        "strip" => path(d, 6.0, colour, ""),
        "broad" => path(d, 12.0, colour, ""),
        "barbed" => {
            let mut barbs = String::new();
            for line in d.split('M').filter(|l| !l.trim().is_empty()) {
                let (pts, mut gone) = (points(&format!("M{line}")), 0.0_f64);
                for w in pts.windows(2) {
                    let ((ax, ay), (bx, by)) = (w[0], w[1]);
                    let long = (bx - ax).hypot(by - ay);
                    let mut t = (9.0 - gone).rem_euclid(18.0);
                    while t < long {
                        let (x, y) = (ax + (bx - ax) * t / long, ay + (by - ay) * t / long);
                        let (l, r, u, o) = (round(x - 4.5), round(x + 4.5), round(y - 4.5), round(y + 4.5));
                        let _ = write!(barbs, "M{l},{u} L{r},{o} M{r},{u} L{l},{o} ");
                        t += 18.0;
                    }
                    gone += long;
                }
            }
            path(d, 4.0, colour, "") + &path(barbs.trim_end(), 2.5, colour, "")
        }
        _ => path(d, 4.0, colour, ""),
    }
}

/// The trappings of a look around the chart already drawn into `c`: a title, a crest and the marking
/// above it, a motto and the marking again below it, a border round all of that, and a seal on the
/// border's foot. Each is set clear of all that is drawn before it. Returns the paper to leave round
/// it all: a little outside a border, a margin where there is none.
pub(crate) fn decorate(c: &mut Canvas<'_>, get: &dyn Fn(&str) -> String, s: &Style) -> f64 {
    let mid = (c.bb[0] + c.bb[2]) / 2.0;
    let (mut top, mut low, ink, hand) = (c.bb[1], c.bb[3], c.ink, c.hand);
    let written = |key: &str| Some(get(key)).filter(|t| !set(t, hand).0.is_empty());
    if let Some(title) = written("title") {
        c.text(&title, mid, top - 45.0, 30.0, 0.0);
        top -= 60.0;
    }
    let (kit, crest) = (kit(&get("mode")), get("crest"));
    let crest = kit.crests.iter().find(|t| t.0 == crest).or_else(|| kit.crests.iter().find(|t| t.0 == s.crest));
    // the chart's own crest, a device or a picture, fills the box a crest of the tables is drawn in
    let (y, own) = (top - 20.0 - 24.0 * 1.8, crest.is_some_and(|t| t.0 == "own"));
    if own && c.device(&get("crestown"), mid, y, (72.0 * 1.8, 48.0 * 1.8), 6.0, false) {
        top -= 20.0 + 48.0 * 1.8;
    } else if let Some(art) = crest.and_then(|t| kit.icons.iter().find(|a| a.id == t.2)) {
        c.art(art, 1.8, mid, y, 6.0, (0.0, 0.0), false);
        top -= 20.0 + 48.0 * 1.8;
    }
    // a classification marking stands at the head and the foot of the sheet, as on a staff document
    let marking = written("marking");
    if let Some(marking) = &marking {
        c.ink = s.line;
        c.text(marking, mid, top - 30.0, 20.0, 0.0);
        c.ink = ink;
    }
    if let Some(footer) = written("footer") {
        c.text(&footer, mid, low + 39.0, 18.0, 0.0);
        low += 48.0;
    }
    if let Some(marking) = &marking {
        c.ink = s.line;
        c.text(marking, mid, low + 30.0, 20.0, 0.0);
        c.ink = ink;
    }

    let [l, t, r, b] = c.bb;
    let around = |m: f64| format!("M{},{} L{},{} L{},{} L{},{} Z", l - m, t - m, r + m, t - m, r + m, b + m, l - m, b + m);
    let border = knob(get, "border", s.border, imperial::BORDERS);
    if border != "none" {
        c.stroke(&around(30.0), 1.0, 0.0, 0.0, if border == "rule" { 3.0 } else { 4.0 }, "");
    }
    if border == "double" || border == "gothic" {
        c.stroke(&around(22.0), 1.0, 0.0, 0.0, 1.5, "");
    }
    if border == "gothic" {
        for (x, y) in [(l - 30.0, t - 30.0), (r + 30.0, t - 30.0), (r + 30.0, b + 30.0), (l - 30.0, b + 30.0)] {
            c.solid("M0,-13 L13,0 L0,13 L-13,0 Z M0,-6 L6,0 L0,6 L-6,0 Z", 1.0, x, y);
        }
    }
    if knob(get, "seal", s.seal, imperial::SEALS) == "wax" {
        // wax pressed onto the foot of the border near its right end, two ribbons hanging from it
        let (x, y) = (r - 60.0, b + if border == "none" { 24.0 } else { 30.0 });
        let ribbons = c.place("M-13,0 L-3,0 L-6,62 L-11.5,55 L-17,62 Z M3,0 L13,0 L17,58 L11.5,51 L6,58 Z", 1.5, x, y, 0.75);
        let wax = c.place(WAX, 1.5, x, y, 0.0);
        let ring = c.place(DOT, 2.4, x, y, 1.0);
        let _ = write!(
            c.out,
            "<path d=\"{ribbons}\" fill=\"#efe3bf\" stroke=\"{ink}\" stroke-width=\"1.5\"/><path d=\"{wax}\" fill=\"#8e1b17\"/><path d=\"{ring}\" fill=\"none\" stroke=\"#5c0f0c\" stroke-width=\"2.5\"/>"
        );
    }
    if border == "none" {
        24.0
    } else {
        4.0
    }
}

/// Which of `RELATIONS` a unit stands in to the unit above it: 0 for its own, then 1 to 4 in their order. Only one
/// that is under a unit, and has none under it, drawn or not, can be an individual: any other is its unit's own.
fn relation(units: &[Unit], i: usize) -> usize {
    let (depth, get) = units[i];
    let r = get("relation");
    let alone = || depth > 0 && units.get(i + 1).is_none_or(|u| u.0 <= depth) && get("units").is_empty();
    RELATIONS.iter().position(|t| t.0 == r).map(|p| p + 1).filter(|&r| r != EMBEDDED || alone()).unwrap_or(0)
}

/// Whether unit `i` is an individual in the unit above it, and is drawn in that one's symbol.
pub fn embedded(units: &[Unit], i: usize) -> bool {
    relation(units, i) == EMBEDDED
}

/// The label of the default command relationship, which the page lists ahead of `RELATIONS`.
const ORGANIC: &str = "Organic";

/// The patterns of the lines to units in each relation: the look's own to a unit's own units, and to the
/// others, in the order of `RELATIONS`, the first of these patterns that the look's own is not.
fn patterns(own: &'static str) -> [&'static str; 4] {
    let mut others = ["dashed", "dotted", "chain", "double"].into_iter().filter(move |p| *p != own);
    [own, others.next().unwrap_or("dashed"), others.next().unwrap_or("dotted"), others.next().unwrap_or("chain")]
}

/// Whether unit `j`, one under unit `i`, is under its command: its own or attached to it, and of its
/// standing. A foe hung under a unit, as a dossier's target is, is no part of its strength.
fn commands(units: &[Unit], i: usize, j: usize) -> bool {
    relation(units, j) < 2 && frame_of(units[j].1).1 == frame_of(units[i].1).1
}

/// Whether unit `i` commands any unit: whether it is a formation, as the key's strength table lists them.
/// One whose units are not drawn says so itself: see `fold`.
fn leads(units: &[Unit], i: usize) -> bool {
    units[i].1("leads") == "1" || under(units, i).any(|j| commands(units, i, j))
}

/// What the "Attached to" field of another unit calls each unit: its designation, with its parent unit's
/// after it where two units share one, "1st Platoon, B Company".
pub fn calls(units: &[Unit]) -> Vec<String> {
    let names: Vec<String> = units.iter().map(|u| u.1("name").trim().to_string()).collect();
    let lower = designations(units);
    let shared = |name: &str| lower.iter().filter(|n| *n == name).count() > 1;
    let call = |i: usize| match over(units, i).map(|p| &names[p]) {
        Some(parent) if !lower[i].is_empty() && !parent.is_empty() && shared(&lower[i]) => format!("{}, {parent}", names[i]),
        _ => names[i].clone(),
    };
    (0..units.len()).map(call).collect()
}

/// The designations that units are attached to units by, in lower case. An individual has none: no unit is attached to one.
fn designations(units: &[Unit]) -> Vec<String> {
    (0..units.len()).map(|i| if embedded(units, i) { String::new() } else { units[i].1("name").trim().to_lowercase() }).collect()
}

/// Whether `to` names unit `j`: its designation, alone or with those of the units above it after it, in their order.
fn names(units: &[Unit], designations: &[String], to: &str, j: usize) -> bool {
    let rest = to.strip_prefix(designations[j].as_str()).filter(|_| !designations[j].is_empty());
    rest.is_some_and(|rest| rest.is_empty() || rest.strip_prefix(", ").is_some_and(|rest| over(units, j).is_some_and(|p| names(units, designations, rest, p))))
}

/// The units that unit `i` can be attached to by the name `to`, in any case. Of all so named they are the nearest, those
/// under the same parent unit before any further off and those under another top unit last, so a copy of a regiment keeps
/// its attachments to itself. Never the unit itself or a unit under it.
fn meant(units: &[Unit], designations: &[String], i: usize, to: &str) -> Vec<usize> {
    let (to, own) = (to.trim().to_lowercase(), i..branch(units, i));
    if to.is_empty() {
        return vec![];
    }
    let all: Vec<usize> = (0..units.len()).filter(|&j| !own.contains(&j) && names(units, designations, &to, j)).collect();
    let near = |p: usize| {
        let under = p..branch(units, p);
        Some(all.iter().copied().filter(|j| under.contains(j)).collect::<Vec<_>>()).filter(|near| !near.is_empty())
    };
    std::iter::successors(over(units, i), |&p| over(units, p)).find_map(near).unwrap_or(all)
}

/// The unit each unit is attached to, if its `attachedto` field names one.
pub fn hosts(units: &[Unit]) -> Vec<Option<usize>> {
    let designations = designations(units);
    // shortcut: of units with the same name, up to the top of the chart, the first is meant, until units have ids
    (0..units.len()).map(|i| meant(units, &designations, i, &units[i].1("attachedto")).first().copied()).collect()
}

/// The `hosts` of a chart as they stand once `new` units have taken the place of its units `gone`: none for a unit whose
/// host is gone, and none for a new one, whose field still says what it said.
pub fn shift(hosts: &[Option<usize>], gone: std::ops::Range<usize>, new: usize) -> Vec<Option<usize>> {
    let place = |host: usize| if host < gone.start { Some(host) } else { (host >= gone.end).then(|| host - gone.len() + new) };
    let mut hosts: Vec<Option<usize>> = hosts.iter().map(|host| host.and_then(place)).collect();
    hosts.splice(gone, vec![None; new]);
    hosts
}

/// What the `attachedto` field of each unit says to name the one it has among `hosts`: what `calls` calls that one or, if
/// that names another unit too, its designation with those of as many units above it as it takes. Where a copy of the unit
/// shares them all, the first of these that names it before any other, as `hosts` reads it. Blank if it has none. One that is
/// now an individual can't be attached to: the first of these that names no unit is written, and `checks` lists it. Where each
/// names another unit, it is the longest, which the fewest share.
pub fn addresses(units: &[Unit], hosts: &[Option<usize>]) -> Vec<String> {
    let (designations, calls) = (designations(units), calls(units));
    let address = |i: usize| {
        let Some(host) = hosts.get(i).copied().flatten().filter(|&h| h < units.len()) else { return String::new() };
        // shortcut: ten designations at most, which the form's field has room for, until a chart needs more
        let above: Vec<String> = std::iter::successors(Some(host), |&p| over(units, p)).map(|p| units[p].1("name").trim().to_string()).take_while(|name| !name.is_empty()).take(10).collect();
        let mut first = None;
        for to in std::iter::once(calls[host].clone()).chain((1..=above.len()).map(|n| above[..n].join(", "))) {
            let all = meant(units, &designations, i, &to);
            if all == [host] || all.is_empty() && embedded(units, host) {
                return to;
            }
            if all.first() == Some(&host) {
                first.get_or_insert(to);
            }
        }
        first.unwrap_or_else(|| if embedded(units, host) { above.join(", ") } else { calls[host].clone() })
    };
    (0..units.len()).map(address).collect()
}

/// Hands `with` the symbols of the chart, in its view (`deploy`), stacked and collapsed as it asks (`fold`),
/// and the places among `units` of the units each stands for, the one it is drawn as first: as many identical
/// units as it says are `alike`, one if it says nothing, then those hidden under them.
pub fn arrange<T>(units: &[Unit], with: impl FnOnce(&[Unit], &[Vec<usize>]) -> T) -> T {
    deploy(units, |units, places| fold(units, places, with))
}

/// The fields of a unit, those that are `told` in the place of its own.
fn telling<'a>(get: &'a dyn Fn(&str) -> String, told: Vec<(&'static str, String)>) -> impl Fn(&str) -> String + 'a {
    move |k: &str| told.iter().find(|t| t.0 == k).map_or_else(|| get(k), |t| t.1.clone())
}

/// The labels that identical units may differ in, besides their designation and strength: the symbol that
/// stands for several shows only those that are the same on all of them.
const VARIES: [&str; 9] = ["throng", "commander", "notes", "location", "sighted", "motto", "deeds", "tag1", "tag2"];

/// Leaves out the units under a collapsed unit and those below the chart's last level (`levels`), and draws
/// identical units side by side as one symbol wherever they or a unit above them are to be stacked. Nothing
/// is lost by it: a symbol that stands for several units holds all that they hold, and names them all. An
/// individual stays with its unit, collapsed or not, and sets that unit apart from every other.
fn fold<T>(units: &[Unit], places: &[usize], with: impl FnOnce(&[Unit], &[Vec<usize>]) -> T) -> T {
    let levels = units[0].1("levels").parse::<usize>().ok().filter(|&l| l > 0).unwrap_or(usize::MAX);
    // the units whose subordinates are left out, and those whose subordinates are stacked
    let shut = &units.iter().map(|u| u.0 + 1 >= levels || u.1("collapsed") == "1").collect::<Vec<bool>>();
    let mut piled = vec![false; units.len()];
    for i in 0..units.len() {
        piled[i] = units[i].1("stacksubs") == "1" || over(units, i).is_some_and(|p| piled[p]);
    }
    if !shut.contains(&true) && !piled.contains(&true) {
        return with(units, &places.iter().map(|&p| vec![p]).collect::<Vec<_>>());
    }
    let open = |i: usize| under(units, i).filter(move |&j| !shut[i] || embedded(units, j));
    // the units left out under one, and how many units those and it are in all
    let hidden = |i: usize| (i + 1..branch(units, i)).filter(move |&j| shut[i] && (units[j].0 > units[i].0 + 1 || !embedded(units, j)));
    let told = |i: usize, k: &str| units[i].1(k).parse::<u64>().unwrap_or(1);
    let number = |i: usize| hidden(i).filter(|&j| !embedded(units, j)).fold(told(i, "many"), |n, j| n.saturating_add(told(j, "many")));
    let tallies = tallies(units);
    let shown: Vec<(String, &str)> = (0..units.len()).map(|i| shown(units, &tallies, i)).collect();
    // identical units have one number: drawn alike but for what may differ, with identical units under them
    let (mut kinds, mut kind) = (vec![], vec![0; units.len()]);
    for i in (0..units.len()).rev().filter(|&i| piled[i]) {
        let get = units[i].1;
        let bare = render(&|k: &str| match k {
            "name" | "count" | "scale" => String::new(),
            "adjust" => shown[i].1.into(),
            _ if VARIES.contains(&k) => String::new(),
            _ => get(k),
        });
        let as_what = if embedded(units, i) { EMBEDDED + i } else { relation(units, i) };
        // a formation is no unit without subordinates, though it is drawn like one where its own are left out
        let this = (as_what, frame_of(get).1, leads(units, i), bare, open(i).map(|j| kind[j]).collect::<Vec<_>>());
        kind[i] = kinds.iter().position(|k| *k == this).unwrap_or_else(|| {
            kinds.push(this);
            kinds.len() - 1
        });
    }
    // each symbol: the identical units it is drawn for, and the units under those that are left out
    let (mut todo, mut drawn): (Vec<Vec<usize>>, _) = ((0..units.len()).rev().filter(|&i| units[i].0 == 0).map(|i| vec![i]).collect(), vec![]);
    while let Some(group) = todo.pop() {
        let mut next: Vec<Vec<usize>> = vec![];
        for (at, first) in open(group[0]).enumerate() {
            let alike = group.iter().filter_map(|&i| open(i).nth(at));
            // an individual listed between two units does not stand between them
            match next.iter_mut().rfind(|g| !embedded(units, g[0])).filter(|last| piled[group[0]] && kind[last[0]] == kind[first]) {
                Some(last) => last.extend(alike),
                None => next.push(alike.collect()),
            }
        }
        todo.extend(next.into_iter().rev());
        let left: Vec<usize> = group.iter().flat_map(|&i| hidden(i)).collect();
        drawn.push((group, left));
    }
    let stand = |(group, left): &(Vec<usize>, Vec<usize>)| {
        let (i, n) = (group[0], group.len());
        if n + left.len() == 1 {
            return vec![];
        }
        let sum = |of: &dyn Fn(usize) -> Tally| group.iter().fold(Tally::default(), |t, &i| t.and(&of(i)));
        let add = |of: &dyn Fn(usize) -> u64| group.iter().fold(0u64, |n, &i| n.saturating_add(of(i)));
        // as the strength, for one of the identical units above it
        let share = |of: &dyn Fn(usize) -> u64| add(&|i| of(i).div_ceil(told(i, "above")));
        let identical = share(&|i| told(i, "many"));
        let (all, hq) = (sum(&|i| tallies[i].clone()), sum(&|i| holds(units, i)));
        let [total, totalkit] = all.told();
        let each: Vec<String> = group.iter().map(|&i| strength(shown[i].0.trim())).collect();
        let equal = !each[0].is_empty() && each.iter().all(|t| *t == each[0]);
        let count = match all.pers() {
            _ if n == 1 => shown[i].0.clone(),
            // the strength that they state, as the one calculated under them may be less
            _ if equal && identical > n as u64 && count_of(&each[0]).is_some() => format!("{identical} units, {}", strength(&multiplied(&|_: &str| each[0].clone(), n as u64)("count"))),
            _ if equal => format!("{n} \u{d7} {}", each[0]),
            t if t.is_empty() => format!("{identical} units"),
            t => format!("{identical} units, {t} {PERS}"),
        };
        let mut told = vec![
            ("name", together(&group.iter().map(|&i| units[i].1("name")).collect::<Vec<_>>())),
            ("count", count),
            ("adjust", shown[i].1.into()),
            ("stack", identical.min(4).to_string()),
            ("total", total),
            ("totalkit", totalkit),
            ("hqcount", if hq.pers == 0 { String::new() } else { hq.pers() }),
            ("hqkit", hq.told()[1].clone()),
            ("leads", if leads(units, i) { "1" } else { "" }.into()),
            ("alike", n.to_string()),
            ("units", share(&number).to_string()),
            ("many", add(&number).to_string()),
        ];
        let says = |i: usize, k: &str| units[i].1(k).trim().to_lowercase();
        told.extend(VARIES.iter().filter(|k| group.iter().any(|&j| says(j, k) != says(i, k))).map(|k| (*k, String::new())));
        told
    };
    let gets: Vec<_> = drawn.iter().map(|symbol| telling(units[symbol.0[0]].1, stand(symbol))).collect();
    let list: Vec<Unit> = drawn.iter().zip(&gets).map(|((group, _), get)| (units[group[0]].0, get as _)).collect();
    with(&list, &drawn.iter().map(|(group, left)| group.iter().chain(left).map(|&i| places[i]).collect()).collect::<Vec<_>>())
}

/// The designations of identical units as one: the words that all share written once, and numbers or single
/// letters that follow one another as a range, "1st–5th Company". Where that is longer than a label, it is
/// the first of them and how many more there are.
fn together(names: &[String]) -> String {
    // a comma is a word, so that "Squad 1, 3rd Platoon" holds the number 1
    let names: Vec<String> = names.iter().map(|name| name.replace(',', " ,")).collect();
    let mut all: Vec<Vec<&str>> = vec![];
    for words in names.iter().map(|name| name.split_whitespace().collect::<Vec<_>>()) {
        if !words.is_empty() && !all.contains(&words) {
            all.push(words);
        }
    }
    let Some(first) = all.first().map(|words| words.as_slice()) else { return String::new() };
    if all.len() == 1 {
        return first.join(" ").replace(" ,", ",");
    }
    // every name keeps a word of its own between those it shares
    let room = all.iter().map(Vec::len).min().unwrap_or(1) - 1;
    let head = (0..room).take_while(|&k| all.iter().all(|w| w[k] == first[k])).count();
    let tail = (0..room - head).take_while(|&k| all.iter().all(|w| w[w.len() - 1 - k] == first[first.len() - 1 - k])).count();
    let mut own: Vec<(Option<u64>, String)> = all
        .iter()
        .map(|w| w[head..w.len() - tail].join(" "))
        .map(|t| match t.as_bytes() {
            // letters are counted far from all numbers
            [c] if c.is_ascii_alphabetic() => (Some(u64::from(*c) + (1 << 40)), t),
            _ => (t.trim_end_matches(char::is_alphabetic).parse().ok(), t),
        })
        .collect();
    if own.iter().all(|t| t.0.is_some()) {
        own.sort_by_key(|t| t.0);
    }
    let runs = own.chunk_by(|a, b| a.0.is_some_and(|n| n.checked_add(1) == b.0)).map(|run| if run.len() > 1 { format!("{}\u{2013}{}", run[0].1, run[run.len() - 1].1) } else { run[0].1.clone() });
    let text = [first[..head].join(" "), runs.collect::<Vec<_>>().join(", "), first[first.len() - tail..].join(" ")].join(" ").replace(" ,", ",").trim().to_string();
    if text.chars().count() > MAX_TEXT { format!("{} and {} more", first.join(" ").replace(" ,", ","), all.len() - 1) } else { text }
}

/// The units in the order and at the depths that a chart draws them in where each that is attached to one of `hosts` is
/// under that one, each by its place among `units`, and whether each is away from the unit it is assigned to: see `deploy`.
fn deployed(units: &[Unit], hosts: Vec<Option<usize>>) -> (Vec<(usize, usize)>, Vec<bool>) {
    let mut view: Vec<(usize, usize)> = units.iter().enumerate().map(|(i, u)| (u.0, i)).collect();
    let mut away = vec![false; units.len()];
    for (i, host) in hosts.into_iter().enumerate() {
        let find = |view: &[(usize, usize)], i: usize| view.iter().position(|v| v.1 == i).unwrap();
        let from = find(&view, i);
        let stop = branch(&view, from);
        // it stays where it is under its own parent unit, and out of a unit that was attached to it or under it
        let Some(host) = host.filter(|&h| over(units, i) != Some(h) && view[from..stop].iter().all(|v| v.1 != h)) else { continue };
        let to = find(&view, host);
        assign(&mut view, from, Spot::Under(to));
        away[i] = true;
    }
    (view, away)
}

/// Hands `with` the units as the chart's view draws them, and the place of each among `units`. The
/// administrative chart is the chart as it is kept. The deployment chart moves each unit that is attached
/// to another, with all under it, last under that one, as an attached unit whose higher formation, unless
/// it names one, is the unit it is assigned to. That unit is reduced if one of its own is now outside it.
/// A unit states its strength and equipment for one unit: its symbol shows those of all the units that it stands for,
/// less what has left them and with what has joined them, and answers all they hold with all under their command as
/// `total` and `totalkit`. Under a symbol that stands for several units are drawn the units of one of those.
fn deploy<T>(units: &[Unit], with: impl FnOnce(&[Unit], &[usize]) -> T) -> T {
    let (view, away) = deployed(units, if units[0].1("view") == VIEWS[0].0 { hosts(units) } else { vec![] });
    let attach = |(n, &(depth, i)): (usize, &(usize, usize))| {
        let (get, away, home, person) = (units[i].1, away[i], over(units, i), embedded(units, i));
        let gone = |j: usize| view[n..branch(&view, n)].iter().all(|v| v.1 != j);
        // its own are the organic units, and those it has detached
        let reduced = under(units, i).any(|j| matches!(relation(units, j), 0 | 3) && gone(j));
        (depth, move |k: &str| match (k, home) {
            // an individual that is attached to a unit is in that one
            // and no unit is one because those under it are now elsewhere
            ("relation", _) if !person => match get(k) {
                _ if away => RELATIONS[0].0.into(),
                r if r == RELATIONS[EMBEDDED - 1].0 => String::new(),
                r => r,
            },
            ("throng", Some(home)) if away && get(k).trim().is_empty() => units[home].1("name"),
            ("adjust", _) if reduced => if ["reinforced", "both"].contains(&get(k).as_str()) { "both" } else { "reduced" }.into(),
            _ => get(k),
        })
    };
    let gets: Vec<_> = view.iter().enumerate().map(attach).collect();
    let list: Vec<Unit> = gets.iter().map(|(depth, get)| (*depth, get as _)).collect();
    let many = many(units);
    let (one, mut held, mut told) = (tallies(units), vec![Tally::default(); view.len()], vec![vec![]; view.len()]);
    // the units that each strength has its mark from: those that leave it open, +, or make it an estimate, ?
    let mut marks: Vec<Vec<(usize, char)>> = vec![vec![]; view.len()];
    for n in (0..view.len()).rev() {
        let i = view[n].1;
        // a symbol stands for those of its units that are in one of the nearest above it that they are assigned under
        let over = std::iter::successors(over(&view, n), |&p| over(&view, p)).map(|p| view[p].1).find(|&p| (p..branch(units, p)).contains(&i));
        let each = over.map_or(1, |p| many[p]);
        let drawn = many[i] / each;
        let get = multiplied(list[n].1, drawn);
        let mut all = holds(units, i).each(|n| n.saturating_mul(many[i]));
        let mut from: Vec<(usize, char)> = [(all.floor, '+'), (all.rough, '?')].into_iter().filter(|m| m.0).map(|m| (i, m.1)).collect();
        for j in under(&list, n).filter(|&j| commands(&list, n, j)) {
            all = all.and(&held[j]);
            from.extend(&marks[j]);
        }
        // a unit that joins one of several: what it adds to each is an estimate, but no equipment comes to none
        let mut now = all.clone().each(|n| n.div_ceil(each));
        let uneven = !all.pers.is_multiple_of(each);
        (now.pers, now.rough) = (all.pers / each, now.rough || uneven);
        // a strength that is stated covers what its own units leave open, but not what those that join it do
        let own = i..branch(units, i);
        let joined = |mark: char| from.iter().any(|m| m.1 == mark && !own.contains(&m.0));
        // the strength and the equipment that so many of it state, where they and all under them now hold `now`
        let states = |times: u64, now: &Tally, uneven: bool| {
            let (get, was) = (multiplied(list[n].1, times), adds_up(units, i, &one).each(|n| n.saturating_mul(times)));
            let (mut count, mut wargear) = (get("count"), get("wargear"));
            let blank = count.trim().is_empty() && leads(units, i);
            // the strength that it states, and its marks, + and ?, as they were and as they are now
            let (stated, old, new) = if blank {
                (Some((was.pers, None)), (was.floor, was.rough), (now.floor, now.rough))
            } else {
                (count_of(&count), (false, false), (joined('+'), joined('?') || uneven))
            };
            if let Some((n, mark)) = stated.filter(|_| (was.pers, old) != (now.pers, new)) {
                let pers = n.saturating_add(now.pers).saturating_sub(was.pers);
                let [figure, _] = Tally { pers, floor: new.0 || mark == Some('+'), rough: new.1 || mark == Some('?'), kit: vec![] }.told();
                // where as many have left it as it states, or more, the calculated strength counts, overridden or not
                count = if pers == 0 && (blank || now.pers < was.pers) { String::new() } else { figure };
            }
            if was.kit != now.kit {
                let held = |t: &Tally, kind: &str| t.kit.iter().find(|k| k.0 == kind).map_or(0, |k| k.2);
                let item = |item: String| match kit_of(&item).pop().map(|(kind, name, n)| (n, held(&was, &kind), held(now, &kind), name)) {
                    Some((n, was, now, name)) if was != now => Some(n.saturating_add(now).saturating_sub(was)).filter(|n| *n > 0).map(|n| format!("{} {name}", thousands(n))),
                    _ => Some(item),
                };
                wargear = items(&wargear).into_iter().filter_map(item).collect::<Vec<_>>().join(", ");
            }
            (count, wargear)
        };
        let (count, wargear) = states(drawn, &now, uneven);
        if overridden(units, i) {
            // the totals above it count what all of them state, as the share of one is rounded
            let every = states(many[i], &all, false);
            (now, all) = (now.stated(&count, &wargear), all.stated(&every.0, &every.1));
            // from here up it leaves open only what it says itself, and what joined it
            if let (Some(_), Some((_, mark))) = (count_of(&every.0), count_of(&get("count"))) {
                from.retain(|m| !own.contains(&m.0));
                from.extend(mark.map(|mark| (i, mark)));
            }
        }
        marks[n] = from;
        let [sum, sumkit] = now.told();
        held[n] = all;
        // the HQ element of a unit that has none under it but those attached to it is what it holds itself
        let hq = |held: &str, own: &str| if !get(own).trim().is_empty() && leads(&list, n) && !leads(units, i) { get(own) } else { get(held) };
        told[n] = vec![("count", count), ("wargear", wargear), ("hqcount", hq("hqcount", "count")), ("hqkit", hq("hqkit", "wargear")), ("total", sum), ("totalkit", sumkit), ("many", many[i].to_string()), ("above", each.to_string())];
        if drawn > 1 {
            told[n].push(("stack", drawn.min(4).to_string()));
        }
    }
    let gets: Vec<_> = list.iter().zip(told).map(|(unit, told)| telling(unit.1, told)).collect();
    let list: Vec<Unit> = list.iter().zip(&gets).map(|(unit, get)| (unit.0, get as _)).collect();
    with(&list, &view.iter().map(|v| v.1).collect::<Vec<_>>())
}

/// The items of a list of equipment, which commas or line breaks stand between. A comma between thousands, "1,200 Spears", is left out.
fn items(t: &str) -> Vec<String> {
    let mut items: Vec<String> = vec![];
    for part in t.split([',', '\n']) {
        match items.last_mut() {
            Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && part.bytes().take_while(u8::is_ascii_digit).count() == 3 => n.push_str(part.trim_end()),
            _ => items.push(part.trim().into()),
        }
    }
    items
}

/// Equipment written in numbers, "3 Leman Russ, 1 Chimera", as (kind, name, count) for each item. The kind
/// is the name in small letters without a plural s, so that "1 Rogal Dorn" and "3 Rogal Dorns" add up; the
/// name is as it is written. An item with no number ahead of it, "Plasma pistol", counts nothing.
fn kit_of(t: &str) -> Vec<(String, String, u64)> {
    let mut kit = vec![];
    for item in items(t) {
        let at = item.find(|c: char| !c.is_ascii_digit()).unwrap_or(item.len());
        let (Ok(n), Some(name)) = (item[..at].parse::<u64>(), item[at..].strip_prefix(' ')) else { continue };
        let name: String = name.trim().chars().take(MAX_TEXT).collect();
        let kind = name.strip_suffix('s').filter(|_| !name.ends_with("ss")).unwrap_or(&name).to_lowercase();
        if !kind.is_empty() {
            add(&mut kit, &[(kind, name, n)]);
        }
    }
    kit
}

/// The most kinds of equipment a list names. A link is not to be trusted: in a chain of formations, each
/// with nine kinds of its own, every row of the key listed every kind under it, and 500 took minutes.
const MAX_KINDS: usize = 40;

/// Adds equipment to a list of it, kind by kind. A kind is named as it was first written, or in the plural
/// if it was ever written so: a total is seldom one. A list takes one kind past `MAX_KINDS`, which tells
/// that there were more, and no new kind after it.
fn add(kit: &mut Vec<(String, String, u64)>, more: &[(String, String, u64)]) {
    for (kind, name, n) in more {
        let room = kit.len() <= MAX_KINDS;
        match kit.iter_mut().find(|k| k.0 == *kind) {
            Some(k) => {
                k.2 = k.2.saturating_add(*n);
                if name.ends_with('s') && !k.1.ends_with('s') {
                    k.1 = name.clone();
                }
            }
            None if room => kit.push((kind.clone(), name.clone(), *n)),
            None => {}
        }
    }
}

/// Equipment in words again: "15 Leman Russ, 3 Vanquisher", ended with "and more" past `most` kinds, `MAX_KINDS` at the most.
fn listed(kit: &[(String, String, u64)], most: usize) -> String {
    let most = most.min(MAX_KINDS);
    let more = (kit.len() > most).then(|| "and more".to_string());
    kit.iter().take(most).map(|k| format!("{} {}", thousands(k.2), k.1)).chain(more).collect::<Vec<_>>().join(", ")
}

/// What a unit holds with all under its command: its personnel, whether that is only a floor (a unit
/// under it gave no count, or a count of at least so many) or an estimate, and its equipment in numbers.
#[derive(Clone, Default)]
struct Tally {
    pers: u64,
    floor: bool,
    rough: bool,
    kit: Vec<(String, String, u64)>,
}

impl Tally {
    /// What a strength and a list of equipment say, as fields hold them. A strength that is no number is only a floor.
    fn of(count: &str, kit: &str) -> Tally {
        let (pers, mark) = count_of(count).unwrap_or((0, Some('+')));
        Tally { pers, floor: mark == Some('+'), rough: mark == Some('?'), kit: kit_of(kit) }
    }

    /// The strength and the equipment as fields, which `of` reads back.
    fn told(&self) -> [String; 2] {
        let count = if self.pers == 0 && self.floor { "0+".into() } else { self.pers() };
        [count, self.kit.iter().map(|k| format!("{} {}", k.2, k.1)).collect::<Vec<_>>().join(", ")]
    }

    /// What this and another hold between them.
    fn and(mut self, more: &Tally) -> Tally {
        (self.pers, self.floor, self.rough) = (self.pers.saturating_add(more.pers), self.floor || more.floor, self.rough || more.rough);
        add(&mut self.kit, &more.kit);
        self
    }

    /// Every figure of it put through `by`.
    fn each(mut self, by: impl Fn(u64) -> u64) -> Tally {
        self.pers = by(self.pers);
        self.kit.iter_mut().for_each(|k| k.2 = by(k.2));
        self
    }

    /// The same with the figures that a strength and a list of equipment state in the place of those it has.
    fn stated(mut self, count: &str, kit: &str) -> Tally {
        let stated = Tally::of(count, kit);
        if count_of(count).is_some() {
            (self.pers, self.floor, self.rough) = (stated.pers, stated.floor, stated.rough);
        }
        for (kind, name, n) in stated.kit {
            // a full list takes no new kind
            add(&mut self.kit, &[(kind.clone(), name, 0)]);
            self.kit.iter_mut().filter(|k| k.0 == kind).for_each(|k| k.2 = n);
        }
        self
    }

    /// The personnel in words: 1,075, at least 40+, about 12?, or nothing when nothing is known.
    fn pers(&self) -> String {
        if self.pers == 0 && self.floor {
            return String::new();
        }
        format!("{}{}", thousands(self.pers), if self.floor { "+" } else if self.rough { "?" } else { "" })
    }
}

/// What a unit holds itself. A formation holds what its HQ holds, as the fields for that say. A unit that
/// commands none holds what its strength and its wargear say, each by itself, and what those same fields say where one is blank.
fn holds(units: &[Unit], i: usize) -> Tally {
    let (get, led) = (units[i].1, under(units, i).any(|j| commands(units, i, j)));
    let own = |hq: &str, stated: &str| if led || get(stated).trim().is_empty() { get(hq) } else { get(stated) };
    let count = own("hqcount", "count");
    let mut t = Tally::of(&count, &own("hqkit", "wargear"));
    // a formation's HQ that gives no count has nobody but whom its units count
    t.floor &= !led || count_of(&count).is_some();
    t
}

/// What unit `i` and all under its command add up to: what it holds itself, and what each unit under it holds, `all`, as
/// many times as that one's symbol stands for units.
fn adds_up(units: &[Unit], i: usize, all: &[Tally]) -> Tally {
    let times = |j: usize| copies(units[j].1);
    under(units, i).filter(|&j| commands(units, i, j)).fold(holds(units, i), |t, j| t.and(&all[j].clone().each(|n| n.saturating_mul(times(j)))))
}

/// Whether the strength and the equipment that formation `i` states count, though they are not what it adds up to: whether its
/// override is ticked.
fn overridden(units: &[Unit], i: usize) -> bool {
    units[i].1("override") == "1" && leads(units, i)
}

/// What each unit holds with all under its command: one unit, of as many as its symbol stands for. The figures of a symbol
/// that a chart's view draws are for all of them, and `deploy` and `fold` answer them as two more fields.
fn tallies(units: &[Unit]) -> Vec<Tally> {
    let mut all = vec![Tally::default(); units.len()];
    for i in (0..units.len()).rev() {
        let (get, total) = (units[i].1, units[i].1("total"));
        all[i] = if !total.is_empty() {
            Tally::of(&total, &get("totalkit"))
        } else if overridden(units, i) {
            adds_up(units, i, &all).stated(&get("count"), &get("wargear"))
        } else {
            adds_up(units, i, &all)
        };
    }
    all
}

/// The strength a unit shows, and its (+) or (-) as an id of `ADJUST`: a formation whose strength is not given
/// shows all held under its command, and units attached to it or detached from it reinforce or reduce it.
fn shown(units: &[Unit], tallies: &[Tally], i: usize) -> (String, &'static str) {
    let get = units[i].1;
    let count = get("count");
    let count = if count.trim().is_empty() && leads(units, i) { tallies[i].pers() } else { count };
    let (set, rel): (String, Vec<usize>) = (get("adjust"), under(units, i).map(|j| relation(units, j)).collect());
    let plus = rel.contains(&1) || set == "reinforced" || set == "both";
    let minus = rel.contains(&3) || set == "reduced" || set == "both";
    (count, ["", "reinforced", "reduced", "both"][usize::from(plus) + 2 * usize::from(minus)])
}

/// What a message calls a unit: its designation, or what it is if it has none.
pub fn who(get: &dyn Fn(&str) -> String) -> String {
    named(get, "name").unwrap_or_else(|| describe(get))
}

/// What unit `i` states that differs from all held under its command, `t`, in words: its strength and its equipment in
/// numbers, both for one unit. Nothing, if it is no formation.
fn mismatches(units: &[Unit], i: usize, t: &Tally) -> Vec<String> {
    let (get, mut out) = (units[i].1, vec![]);
    if !leads(units, i) {
        return out;
    }
    if let Some((n, None)) = count_of(&get("count")) {
        // a total that is only a floor is at odds with less than that
        if if t.floor { n < t.pers } else { !t.rough && n != t.pers } {
            out.push(format!("strength is {}, but the HQ element and subordinate units total {}{}", thousands(n), if t.floor { "at least " } else { "" }, thousands(t.pers)));
        }
    }
    for (kind, name, n) in kit_of(&get("wargear")) {
        let has = t.kit.iter().find(|k| k.0 == kind).map(|k| k.2);
        // a full list had no room for new kinds, so one that it lacks may be held all the same
        if has.is_none() && t.kit.len() > MAX_KINDS {
            continue;
        }
        let has = has.unwrap_or(0);
        if has != n {
            out.push(format!("equipment lists {} {name}, but the HQ element and subordinate units total {}", thousands(n), thousands(has)));
        }
    }
    out
}

/// What the form says of the figures of the first of `units`, which has the rest under it: what its strength comes to, if
/// there is anything to say, and what it states that does not match its total, overridden or not.
pub fn figures(units: &[Unit]) -> (String, Vec<String>) {
    let (get, led) = (units[0].1, leads(units, 0));
    let (n, sum, count) = (copies(get), adds_up(units, 0, &tallies(units)), get("count"));
    let (total, blank) = (sum.pers(), count.trim().is_empty());
    let mut hint = String::new();
    if n > 1 {
        let one = if blank && led { total.clone() } else { count };
        let all = strength(&multiplied(&|_: &str| one.clone(), n)("count"));
        hint = if all.is_empty() { "Strength of one unit. ".into() } else { format!("Strength of one unit. {n} units: {all}. ") };
    }
    if led && !total.is_empty() {
        let on = if get("view").is_empty() { "" } else { " on the administrative chart" };
        hint += &format!("Calculated total{on}: {total} {PERS}.{}", if blank { "" } else { " Leave blank to use it." });
    }
    (hint.trim().into(), mismatches(units, 0, &sum))
}

/// What does not add up in a chart, in words, for the page to list, each with the unit that can be told to
/// override it, if one can: a formation whose personnel or equipment, as its own fields state them, differ from
/// all held under its command; and units alike in folk, type and wargear that wear different marks in their
/// frames, where the mark above the icon is set by the unit's arms and, with equipment in numbers, the mark
/// below by how that moves.
pub fn checks(units: &[Unit]) -> Vec<(String, Option<usize>)> {
    let tallies = tallies(units);
    let who = |i: usize| who(units[i].1);
    let mut out = vec![];
    for i in (0..units.len()).filter(|&i| !overridden(units, i)) {
        // one item for each unit, as its override keeps all its figures
        let odd = mismatches(units, i, &tallies[i]).join("; ");
        if !odd.is_empty() {
            out.push((format!("{}: {odd}.", who(i)), Some(i)));
        }
    }
    let designations = designations(units);
    for (i, to) in units.iter().map(|u| u.1("attachedto").trim().to_string()).enumerate().filter(|(_, to)| !to.is_empty()) {
        match meant(units, &designations, i, &to).len() {
            0 => out.push((format!("{}: attached to {to}, but no unit it can be attached to has that designation.", who(i)), None)),
            1 => {}
            n => out.push((format!("{}: attached to {to}, but {n} equally near units have that designation. The first one is used.", who(i)), None)),
        }
    }
    for i in 0..units.len() {
        if units[i].1("relation") == RELATIONS[EMBEDDED - 1].0 && !embedded(units, i) {
            out.push((format!("{}: an embedded individual needs a parent unit and can't have subordinates. It is drawn as a unit.", who(i)), None));
        }
    }
    let mut first: Vec<((String, String, String), usize)> = vec![];
    for i in 0..units.len() {
        let get = units[i].1;
        let gear = get("wargear").trim().to_lowercase();
        if gear.is_empty() || embedded(units, i) || instead(get).is_some() {
            continue;
        }
        let marks = |get: &dyn Fn(&str) -> String| (get("mod1"), if kit_of(&gear).is_empty() { String::new() } else { get("mod2") });
        // a unit's own device makes it a type of its own
        let alike = (get("folk"), if emblem(get) { format!("emblem {}", get("emblem")) } else { get("icon") }, gear.clone());
        match first.iter().find(|f| f.0 == alike) {
            Some(&(_, j)) if marks(units[j].1) != marks(get) => {
                out.push((format!("{} and {} have the same unit type and equipment but different modifiers.", who(j), who(i)), None));
            }
            Some(_) => {}
            None => first.push((alike, i)),
        }
    }
    for (i, u) in units.iter().enumerate() {
        // a ratio just under 3 to 1 shown as 2.9, never as 3.0
        out.extend(faint(u.1).into_iter().filter(|_| instead(u.1).is_none()).map(|(a, b, r)| (format!("{}: {a} is too faint on {b} (contrast {:.1}:1, needs 3:1).", who(i), r.min(2.9)), None)));
    }
    if crowded(units, &LABELS) {
        out.push((format!("This chart has too much text. Labels are cut to {MAX_TEXT} characters."), None));
    }
    out
}

/// What the force of a chart is called: as the chart is titled, else as its top unit is, with how many more top units it has.
pub fn force(units: &[Unit]) -> String {
    deploy(units, |units, _| {
        let more = units.iter().filter(|u| u.0 == 0 && frame_of(u.1).1 == frame_of(units[0].1).1).count() - 1;
        named(units[0].1, "title").unwrap_or_else(|| who(units[0].1) + &if more > 0 { format!(" and {more} more") } else { String::new() })
    })
}

/// What `compare` calls the echelon of a unit that has none.
const NO_ECHELON: &str = "Echelon unspecified";

/// Whether two echelons are the same one, as the "Regiment" of the one mode is the "Regiment / Chapter" of the other.
fn alike(a: &str, b: &str) -> bool {
    a.split(" / ").next() == b.split(" / ").next()
}

/// A label without what it says in brackets or after a comma: "Infantry (line, rifle, shock troops)" is infantry.
fn brief(label: &str) -> &str {
    label.split([',', '(']).next().map(str::trim_end).filter(|t| !t.is_empty()).unwrap_or(label)
}

/// The personnel of a chart's force, and its rows of `compare`, one for each of the `echelons` among them. The force is what
/// the chart's strength counts, its top units and all under their command, in the chart's view: no unit that is in support,
/// detached or of another affiliation than the first top unit is part of it.
fn muster(units: &[Unit], echelons: &[&'static str]) -> (u64, Vec<(&'static str, String)>) {
    // who commands it, what it comes to, how many there are of each unit, none of one that is no part of it, and which have
    // units of it under them
    let (commanders, sum, many, leads) = deploy(units, |list, places| {
        let (tallies, mut many, mut leads) = (tallies(list), many(units), vec![false; units.len()]);
        let (mut commanders, mut sum) = (vec![], Tally::default());
        for (n, &i) in places.iter().enumerate() {
            let own = frame_of(list[n].1).1 == frame_of(list[0].1).1;
            match over(list, n) {
                None if own => {
                    commanders.extend(capped(list[n].1, "commander", MAX_LABEL));
                    sum = sum.and(&tallies[n]);
                }
                Some(p) if own && many[places[p]] > 0 && !matches!(relation(list, n), 2 | 3) => leads[places[p]] |= !embedded(list, n),
                _ => many[i] = 0,
            }
        }
        (commanders, sum, many, leads)
    });
    let part = || (0..units.len()).filter(|&i| many[i] > 0);
    let count = |which: &dyn Fn(usize) -> bool| thousands(part().filter(|&i| which(i)).fold(0, |n, i| n.saturating_add(many[i])));
    let person = |i: usize| embedded(units, i);
    // a headquarters has the echelon of the formation that it commands, and is not one more of those
    let size = |i: usize| match kit(&units[i].1("mode")).sizes.iter().find(|s| s.0 == units[i].1("size")) {
        _ if units[i].1("command") == "1" => brief(MARKS[0]),
        found => found.map_or(NO_ECHELON, |s| echelon(s.1)),
    };

    let mut rows = vec![("Commander", commanders.join(", ")), ("Strength", strength(&sum.pers())), ("Units", count(&|i| !person(i)))];
    rows.extend(echelons.iter().map(|words| (*words, count(&|i| !person(i) && alike(size(i), words)))));
    rows.push(("Embedded individuals", count(&person)));
    rows.extend(STATUSES[1..].iter().map(|s| (brief(s.1), count(&|i| !person(i) && units[i].1("status") == s.0))));
    rows.push((brief(MARKS[2]), count(&|i| !person(i) && units[i].1("feint") == "1")));
    // the types of the units that have none under them: the others are made up of these
    let mut types = vec![];
    for i in part().filter(|&i| !person(i) && !leads[i]) {
        let kind = icon_words(units[i].1);
        let kind = kind.as_deref().map_or("Type unspecified", brief);
        add(&mut types, &[(kind.into(), format!("\u{d7} {kind}"), many[i])]);
    }
    rows.extend([("Units without subordinates", listed(&types, MAX_KINDS)), ("Equipment", listed(&sum.kit, MAX_KINDS))]);
    (sum.pers, rows)
}

/// Two forces, each the units of a chart, compared: a row for each thing that either has, what it is and what each has of it.
pub fn compare(forces: [&[Unit]; 2]) -> Vec<(&'static str, [String; 2])> {
    // the echelons by the words for them, whatever a chart calls them: largest first, as each force's mode has them
    let mut echelons: Vec<&str> = vec![];
    for units in forces {
        let mut at = 0;
        for words in kit(&units[0].1("mode")).sizes.iter().rev().map(|s| echelon(s.1)) {
            at = 1 + echelons.iter().position(|e| alike(e, words)).unwrap_or_else(|| {
                echelons.insert(at, words);
                at
            });
        }
    }
    echelons.extend([brief(MARKS[0]), NO_ECHELON]);
    let [(a, left), (b, right)] = forces.map(|units| muster(units, &echelons));
    let mut rows: Vec<(&str, [String; 2])> = left.into_iter().zip(right).map(|(l, r)| (l.0, [l.1, r.1])).collect();
    if a.min(b) > 0 {
        // to one decimal, after the strengths
        rows.insert(2, ("Force ratio", [a, b].map(|n| ((n as f64 / a.min(b) as f64 * 10.0).round() / 10.0).to_string())));
    }
    rows.retain(|r| r.1.iter().any(|cell| !cell.is_empty() && cell != "0"));
    for cell in rows.iter_mut().flat_map(|r| &mut r.1).filter(|cell| cell.is_empty()) {
        *cell = "\u{2013}".into();
    }
    rows
}

/// The colours a unit was given that stand too close to what lies behind them to be read, about 3 to 1 in
/// contrast or less, each as (what, on what, the contrast): what is drawn inside its frame on its field and on
/// the second colour of its livery, its field on that second colour where the two are of one hue, and in an
/// outline look, where a colour of its own is its ink, that colour on the paper. Only a pair with a colour the
/// user picked in it is judged, never a look's own tones against each other; two fills of different hues are
/// told apart by their hue, unless they stand under 1.5 to 1, where hue alone tells little. What its frame holds
/// is judged only where something in it is drawn in ink: a picture keeps its own colours.
fn faint(get: &dyn Fn(&str) -> String) -> Vec<(&'static str, &'static str, f64)> {
    let (look, rank) = (style(get), frame_of(get).1);
    let tones = look.tones[rank];
    let (fill, colour, colour2, chargecolour) = (get("fill"), get("colour"), get("colour2"), get("chargecolour"));
    let custom = hex(&colour).filter(|_| fill == "custom");
    // what lies behind the charge, and the mark's ink, as `render` draws them: the paper where nothing is filled
    let (field, ink) = colours(look, rank, &fill, &colour);
    let field = if field == "none" { look.paper } else { field };
    let own_ink = look.outline && custom.is_some();
    let own_field = !look.outline && custom.is_some();
    let charged = hex(&chargecolour).filter(|_| get("charge") == "custom");
    let charge = charged.unwrap_or(ink);
    let on = if field == look.paper { "the background" } else { "the fill" };
    // what its frame holds in ink, as `render` draws it: an inscription, else its own device unless that is a
    // picture, else its icon; and the marks above and below, or the text where no mark is
    let kit = kit(&get("mode"));
    let has = |table: &[Art], key: &str| {
        let v = get(key);
        table.iter().any(|a| a.id == v)
    };
    let slot = |table: &[Art], key: &str, tag: &str| has(table, key) || !get(tag).trim().is_empty();
    let held = if !get("inscription").trim().is_empty() {
        true
    } else if emblem(get) {
        picture(&get("emblem")).is_none()
    } else {
        has(kit.icons, "icon")
    };
    let inked = held || slot(kit.mod1, "mod1", "tag1") || slot(kit.mod2, "mod2", "tag2");
    let mut pairs = vec![];
    // a colour of its own is the ink of the outline and the labels, on the paper
    if own_ink {
        pairs.push(("the custom colour", ink, "the background", look.paper));
    }
    if inked && (charged.is_some() || own_field) {
        pairs.push(("the icon", charge, on, field));
    }
    if LIVERIES.iter().any(|l| l.0 == get("livery")) {
        // with none given, the standing's dark tone, as `render` draws it
        let (given, second) = (hex(&colour2), hex(&colour2).unwrap_or(tones[2]));
        if inked && (charged.is_some() || own_ink || given.is_some()) {
            pairs.push(("the icon", charge, "the second colour", second));
        }
        if (own_field || given.is_some()) && (contrast(second, field) < 1.5 || !hues_differ(second, field)) {
            pairs.push(("the second colour", second, on, field));
        }
    }
    pairs.into_iter().map(|(a, x, b, y)| (a, b, contrast(x, y))).filter(|p| p.2 < 3.0).collect()
}

/// The contrast of two colours, `#rrggbb` each, as WCAG reckons it from their relative luminance: from 1 to 1
/// for one colour to 21 to 1 for black on white.
pub(crate) fn contrast(a: &str, b: &str) -> f64 {
    let lum = |c: &str| {
        let ch = |k: usize| {
            let v = u8::from_str_radix(c.get(k..k + 2).unwrap_or("00"), 16).unwrap_or(0) as f64 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(1) + 0.7152 * ch(3) + 0.0722 * ch(5)
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Whether two colours, `#rrggbb` each, are of different hues: more than 30 degrees apart round the colour
/// wheel, or one grey and the other not.
fn hues_differ(a: &str, b: &str) -> bool {
    let hue = |c: &str| {
        let [r, g, b] = [1, 3, 5].map(|k| u8::from_str_radix(c.get(k..k + 2).unwrap_or("00"), 16).unwrap_or(0) as f64 / 255.0);
        let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
        // shortcut: a fixed floor for grey; weigh chroma against lightness if pale tints are misjudged
        (hi - lo >= 0.1).then(|| {
            let h = if hi == r { (g - b) / (hi - lo) } else if hi == g { 2.0 + (b - r) / (hi - lo) } else { 4.0 + (r - g) / (hi - lo) };
            (h * 60.0).rem_euclid(360.0)
        })
    };
    match (hue(a), hue(b)) {
        (Some(x), Some(y)) => (x - y).abs().min(360.0 - (x - y).abs()) > 30.0,
        (x, y) => x.is_some() != y.is_some(),
    }
}

/// Text broken at its spaces into lines that `width` finds no wider than `room`: as runs of a key's line,
/// or into its lines. A word wider than the room has a line of its own.
fn wrap(t: &str, width: &dyn Fn(&str) -> f64, room: f64) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    for word in t.split_whitespace() {
        match lines.last_mut() {
            Some(line) if width(&format!("{line} {word}")) <= room => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// Text on one line if `width` finds it no wider than `room`, else in two, broken at the space that leaves
/// them most even: the words of a key's picture, never more than two lines to a row.
fn halve(t: &str, width: &dyn Fn(&str) -> f64, room: f64) -> Vec<String> {
    let words: Vec<&str> = t.split_whitespace().collect();
    let two = |k: usize| [words[..k].join(" "), words[k..].join(" ")];
    let wider = |k: usize| two(k).iter().map(|l| width(l)).fold(0.0, f64::max);
    match (1..words.len()).min_by(|&a, &b| wider(a).total_cmp(&wider(b))) {
        Some(k) if width(t) > room => two(k).to_vec(),
        _ => vec![words.join(" ")],
    }
}

/// The height of a row of a chart's key: its pictures are shrunk to fit it.
pub(crate) const ROW: f64 = 64.0;

/// A thing a chart's key shows: its picture, the picture's viewBox and the scale to draw it at, and the words for it.
pub(crate) type Item = (String, [f64; 4], f64, String);

/// What a chart's key shows: a picture and a few words for every frame, icon, mark and line the chart
/// shows, each once, in the order the chart first shows them; and last, where the chart uses one of the
/// rows a unit writes of its own, apart from them, a mark that reads out which field stands where (`READING`).
fn legend(units: &[Unit], look: &Style) -> (Vec<Item>, Option<Item>) {
    let top = units[0].1;
    let (kit, hand) = (kit(&top("mode")), hand(top, false));
    let mut items: Vec<Item> = vec![];
    // Each once: once for each thing of a kind and the words for it, so that a badge and a colour may share a name;
    // and of a kind a unit makes its own, once for each it makes, `which` (its device, or its echelon as written).
    let mut kinds: Vec<(&str, String)> = vec![];
    let mut put = |(kind, which): (&'static str, &str), (picture, vb, k): (String, [f64; 4], f64), words: &str| {
        if !items.iter().zip(&kinds).any(|(i, k)| i.3 == words && k.0 == kind && k.1 == which) {
            items.push((picture, vb, k, words.to_string()));
            kinds.push((kind, which.to_string()));
        }
    };
    // a picture of what `render` draws, the title cut away, shrunk to a row unless `k` says otherwise
    let cut = |svg: String, k: f64| {
        let (at, vb) = (svg.find("</title>").map_or(0, |at| at + "</title>".len()), viewbox(&svg));
        (svg[at..svg.len() - "</svg>".len()].to_string(), vb, round(k.min(ROW / vb[3])))
    };
    // what an image replaces is not on the chart, so a sample of what such a unit shows looks like the first symbol that is
    let replaced: Vec<bool> = units.iter().map(|u| instead(u.1).is_some()).collect();
    let model = |i: usize| if replaced[i] { replaced.iter().position(|r| !r).unwrap_or(i) } else { i };
    // a mark of one thing alone, in the frame, colours and lettering of the unit `i` that first shows it, shrunk to a row
    let bare = |i: usize, k: &str| match k {
        "mode" | "style" | "frames" | "lettering" | "folk" | "standing" | "fill" | "colour" | "charge" | "chargecolour" | "livery" | "colour2" | "rim" | "hatch" | "pip" => units[model(i)].1(k),
        _ => String::new(),
    };
    let sample = |i: usize, set: &[(&str, &str)]| cut(render(&|k: &str| set.iter().find(|s| s.0 == k).map_or_else(|| bare(i, k), |s| s.1.to_string())), 0.45);
    let find = |table: &'static [Art], id: String| table.iter().find(|a| a.id == id);
    // the strength table says how many "PERS" the HQ of a formation holds
    let staffed = (0..units.len()).any(|i| leads(units, i) && count_of(&units[i].1("hqcount")).is_some());
    let gets: Vec<_> = units.iter().zip(&replaced).map(|(u, &replaced)| visible(u.1, replaced)).collect();
    let units = &units.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect::<Vec<Unit>>()[..];

    // frames: by standing where the look shapes them so, else by folk or service, with the standing if there are several
    let framing = knob(top, "frames", look.framing, imperial::FRAMINGS);
    let symbols = || (0..units.len()).filter(|&i| !replaced[i]);
    let ranks: Vec<usize> = symbols().map(|i| frame_of(units[i].1).1).collect();
    for i in symbols() {
        let (frame, rank) = frame_of(units[i].1);
        let standing = kit.standings[rank].1;
        let words = match framing {
            "app6" | "plain" => standing.to_string(),
            _ if ranks.iter().any(|&r| r != ranks[0]) => format!("{}, {}", frame.label, standing.split([' ', ',']).next().unwrap_or("").to_lowercase()),
            _ => frame.label.to_string(),
        };
        put(("", ""), sample(i, &[]), &words);
    }
    // what dresses a frame, each alone in it: the division of its field, its rim, its hatching, and what a colour
    // of its own stands for, as a swatch of it
    for (i, u) in units.iter().enumerate() {
        if let Some(l) = LIVERIES.iter().find(|l| l.0 == u.1("livery")) {
            put(("", ""), sample(i, &[("rim", ""), ("hatch", "")]), &format!("Livery: {}", l.1.to_lowercase()));
        }
        if let Some(r) = RIMS.iter().find(|r| r.0 == u.1("rim")) {
            put(("", ""), sample(i, &[("livery", ""), ("hatch", "")]), &format!("{} outline", r.1));
        }
        if let Some(h) = HATCHES.iter().find(|h| h.0 == u.1("hatch")) {
            put(("", ""), sample(i, &[("livery", ""), ("rim", "")]), &format!("{} hatching", h.1));
        }
        let colour = u.1("colour");
        if let (Some(c), Some(name), "custom") = (hex(&colour), named(u.1, "colourname"), u.1("fill").as_str()) {
            let swatch = format!("<path d=\"M0,0 L48,0 L48,32 L0,32 Z\" fill=\"{c}\" stroke=\"{}\" stroke-width=\"2\"/>", look.ink);
            put(("colour", ""), (swatch, [-1.0, -1.0, 50.0, 34.0], 1.0), &name);
        }
    }
    // the icons, where no inscription stands in their place, and the devices worn in their place, by their names
    for (i, u) in units.iter().enumerate() {
        if !set(&u.1("inscription"), hand).0.is_empty() {
            continue;
        }
        if emblem(u.1) {
            let device = u.1("emblem");
            put(("emblem", &device), sample(i, &[("emblem", &device)]), &named(u.1, "emblemname").unwrap_or_else(|| OWN[0].into()));
        } else if let Some(a) = find(kit.icons, u.1("icon")) {
            put(("", ""), sample(i, &[("icon", a.id)]), a.label);
        }
    }
    // the echelons, largest first, in words without the marks their labels start with: "II Battalion" is a battalion;
    // its marks as the first unit that draws them draws them, and each way a unit writes it out instead
    for s in kit.sizes.iter().rev() {
        // or as the chart's setting calls it
        let words = sizename(top, s.0).unwrap_or_else(|| echelon(s.1).to_string());
        for (i, u) in units.iter().enumerate().filter(|u| u.1 .1("size") == s.0) {
            let written = u.1("sizetext").trim().to_string();
            put(("size", &written), sample(i, &[("size", s.0), ("sizetext", &written)]), &words);
        }
    }
    // honours, three of each kind
    for (i, u) in units.iter().enumerate() {
        if let Some(a) = find(kit.pips, u.1("pip")).or(kit.pips.first()).filter(|_| honours(u.1) > 0) {
            put(("", ""), sample(i, &[("pips", "3"), ("pip", a.id)]), &format!("{} honours", a.label));
        }
    }
    for (table, key) in [(kit.mod1, "mod1"), (kit.mod2, "mod2")] {
        for (i, u) in units.iter().enumerate() {
            if let Some(a) = find(table, u.1(key)) {
                put(("", ""), sample(i, &[(key, a.id)]), a.label);
            }
        }
    }
    // the badges beside the frames, by their names
    for (i, u) in units.iter().enumerate() {
        if draws(&u.1("badge")) {
            let device = u.1("badge");
            put(("badge", &device), sample(i, &[("badge", &device)]), &named(u.1, "badgename").unwrap_or_else(|| OWN[1].into()));
        }
    }
    for (n, (key, value)) in [("command", "1"), ("warband", "1"), ("feint", "1"), ("stack", "2")].into_iter().enumerate() {
        let shows = |u: &Unit| if key == "stack" { copies(u.1) > 1 } else { u.1(key) == "1" };
        if let Some(i) = units.iter().position(shows) {
            put(("", ""), sample(i, &[(key, value)]), MARKS[n]);
        }
    }
    // the statuses, then reinforced and reduced together, each in the order of its table
    for s in &STATUSES[1..] {
        if let Some(i) = units.iter().position(|u| u.1("status") == s.0) {
            put(("", ""), sample(i, &[("status", s.0)]), s.1);
        }
    }
    for a in ADJUST {
        if let Some(i) = units.iter().position(|u| u.1("adjust") == a.0) {
            put(("", ""), sample(i, &[("adjust", a.0)]), a.1);
        }
    }
    let moves = |u: &Unit| u.1("direction").trim().parse::<f64>().is_ok_and(f64::is_finite);
    if let Some(i) = units.iter().position(moves).filter(|_| !STILL.contains(&top("display").as_str())) {
        put(("", ""), sample(i, &[("direction", "90")]), MARKS[4]);
    }
    let patterns = patterns(knob(top, "lines", look.lines, imperial::LINES));
    for (k, pattern) in patterns.iter().enumerate() {
        if (0..units.len()).any(|i| units[i].0 > 0 && relation(units, i) == k) {
            put(("", ""), (wire("M0,0 L72,0", look.line, pattern, look.paper), [0.0, -10.0, 72.0, 20.0], 1.0), if k == 0 { ORGANIC } else { RELATIONS[k - 1].1 });
        }
    }
    // an individual in its unit's mark, the first there is
    if let Some((i, p)) = (0..units.len()).find(|&i| embedded(units, i)).and_then(|i| Some((i, over(units, i)?))) {
        put(("", ""), cut(carry(&|k: &str| bare(p, k), &[&|k: &str| bare(i, k)]).0, 0.45), RELATIONS[EMBEDDED - 1].1);
    }
    // a strength is drawn where labels are, and never beside an individual
    if staffed || (0..units.len()).any(|i| units[i].1("labels") == "1" && !embedded(units, i) && strength(&units[i].1("count")).split(|c: char| !c.is_alphanumeric()).any(|w| w.eq_ignore_ascii_case(PERS))) {
        put(("", ""), (String::new(), [0.0; 4], 1.0), MARKS[5]);
    }
    // Label positions: the bare frame of the first symbol, with the name of each field the chart shows written where that field
    // stands, and the first badge where badges stand. Only for a chart that uses a row a unit writes of its own, so
    // that a chart made before keeps its key.
    let shown = |u: &Unit, key: &str| match key {
        "tag1" | "tag2" => !u.1(key).trim().is_empty() && find(if key == "tag1" { kit.mod1 } else { kit.mod2 }, u.1(if key == "tag1" { "mod1" } else { "mod2" })).is_none(),
        "sizetext" => !u.1(key).trim().is_empty(),
        "badge" => draws(&u.1(key)),
        _ => u.1("labels") == "1" && !u.1(key).trim().is_empty() && !HIDDEN.iter().any(|h| h.0 == u.1("display") && h.1.contains(&key)),
    };
    // an individual's labels stand elsewhere, beside its symbol
    let uses = |key: &str| (0..units.len()).any(|i| shown(&units[i], key) && !embedded(units, i));
    // the badge takes its place in it, but explains too little to call it up alone
    let mut reading = None;
    if ["tag1", "tag2", "sizetext", "motto", "deeds"].into_iter().any(uses) {
        let badge = units.iter().map(|u| u.1("badge")).find(|b| draws(b)).unwrap_or_default();
        let svg = render(&|k: &str| match k {
            "mode" | "style" | "frames" | "lettering" | "folk" | "standing" => units[model(0)].1(k),
            "labels" => "1".into(),
            "badge" => badge.clone(),
            _ => READS.iter().find(|r| r.0 == k && uses(k)).map_or(String::new(), |r| r.1.into()),
        });
        let (picture, vb, _) = cut(svg, 1.0);
        reading = Some((picture, vb, 1.0, READING.to_string()));
    }
    (items, reading)
}

/// The key's labels for a custom icon and for a badge that the unit gives no name.
pub(crate) const OWN: [&str; 2] = ["Custom icon", "Unit badge"];

/// The heading of the key's last entry: a sample symbol with the name of each field written where that
/// field is drawn. It is drawn full size, under the key's other pictures, so the names are as large as
/// the rest of the key's text.
const READING: &str = "Label positions";

/// (field, its name on the form) of the fields that the `READING` sample names.
#[rustfmt::skip]
const READS: &[(&str, &str)] = &[
    ("sighted", "Date-time group"), ("location", "Location"), ("wargear", "Equipment"), ("name", "Designation"),
    ("commander", "Commander"), ("notes", "Notes"), ("throng", "Higher formation"), ("motto", "Motto"),
    ("deeds", "Battle honours"), ("count", "Strength"), ("tag1", "Text"), ("tag2", "Text"), ("sizetext", "Echelon"),
];

/// A line of a key, capitals 20 tall, which may be longer than a label: the runs it is set in, each of no more letters than a
/// label has and after the room it takes up to the next, and the width of it all.
fn long(t: &str, hand: Hand) -> (Vec<(f64, String)>, f64) {
    let space = (set("A A", hand).1 - 2.0 * set("A", hand).1) * 20.0 / 6.0;
    let room = |run: &str| set(run, hand).1 * 20.0 / 6.0 + space;
    let runs: Vec<(f64, String)> = wrap(t, &|run| run.chars().count() as f64, MAX_TEXT as f64).into_iter().map(|run| (room(&run), run)).collect();
    let width = runs.iter().map(|r| r.0).sum::<f64>() - space;
    (runs, width)
}

/// Writes such a line with its middle at `y`, anchored at `x` as `Canvas::text` anchors one.
fn write_long(c: &mut Canvas<'_>, t: &str, x: f64, y: f64, anchor: f64) {
    let (runs, width) = long(t, c.hand);
    let mut at = x - width * (1.0 - anchor) / 2.0;
    for (room, run) in runs {
        c.text(&run, at, y, 20.0, 1.0);
        at += room;
    }
}

/// The first part of a chart's key, drawn from (0, 0) down and to the right: the `items` of its legend in a grid read down
/// each column, each row ROW high. Every picture is centred in a slot as wide as the widest, so that all the words start
/// alike, every column is as wide as its widest, and there are as few rows as leave the grid no wider than `wide`. Returns
/// how far it reaches to the right and down.
pub(crate) fn grid(c: &mut Canvas<'_>, items: &[Item], wide: f64) -> (f64, f64) {
    let hand = c.hand;
    let width = |t: &str| long(t, hand).1;
    c.text("Key", 0.0, 12.0, 24.0, 1.0);
    let slot = items.iter().map(|i| i.1[2] * i.2).fold(0.0, f64::max);
    let cells: Vec<(Vec<String>, f64)> = items
        .iter()
        .map(|i| {
            let lines = halve(&i.3, &width, 340.0);
            let w = slot + 14.0 + lines.iter().map(|l| width(l)).fold(0.0, f64::max);
            (lines, w)
        })
        .collect();
    let columns = |rows: usize| cells.chunks(rows).map(|col| col.iter().map(|c| c.1).fold(0.0, f64::max)).collect::<Vec<f64>>();
    let fits = |cols: &[f64]| cols.iter().sum::<f64>() + 48.0 * cols.len().saturating_sub(1) as f64 <= wide;
    let rows = (1..cells.len()).find(|&r| fits(&columns(r))).unwrap_or(cells.len()).max(1);
    let (mut x, mut right, mut bottom) = (0.0_f64, 0.0_f64, 48.0 + ROW);
    for ((column, texts), cw) in items.chunks(rows).zip(cells.chunks(rows)).zip(columns(rows)) {
        for (r, ((picture, vb, k, _), (lines, _))) in column.iter().zip(texts).enumerate() {
            let y = 48.0 + r as f64 * (ROW + 16.0);
            let (pw, ph) = (vb[2] * k, vb[3] * k);
            if !picture.is_empty() {
                let _ = write!(c.out, "<g transform=\"translate({},{}) scale({k})\">{picture}</g>", round(x + (slot - pw) / 2.0 - vb[0] * k), round(y + (ROW - ph) / 2.0 - vb[1] * k));
            }
            for (m, line) in lines.iter().enumerate() {
                write_long(c, line, x + slot + 14.0, y + ROW / 2.0 + (m as f64 - (lines.len() - 1) as f64 / 2.0) * 26.0, 1.0);
            }
            bottom = bottom.max(y + ROW);
        }
        right = x + cw;
        x += cw + 48.0;
    }
    (right, bottom)
}

/// A chart's key, drawn from (0, 0) down and to the right: the `items` of its legend in rows no wider than
/// `wide`, then a table of the strength of every formation, all that it holds with all under its command,
/// and what its HQ holds itself. Returns the drawing, its width and its height; with `dry`, only measured,
/// the width and height alone.
fn key(units: &[Unit], tallies: &[Tally], look: &Style, (items, reading): (&[Item], Option<&Item>), wide: f64, dry: bool) -> (String, f64, f64) {
    let top = units[0].1;
    let mut c = Canvas { out: String::new(), bb: [0.0; 4], ink: look.ink, hand: hand(top, false), dry };
    let hand = c.hand;
    let width = |t: &str| long(t, hand).1;
    // where images are all that is drawn, the strengths take the place of the grid
    let (mut right, mut bottom) = if items.is_empty() { (0.0, -48.0) } else { grid(&mut c, items, wide) };
    // the mark that reads out the fields, if there is one, under the grid and larger than the rest
    if let Some((picture, vb, k, words)) = reading {
        let y = bottom + 60.0;
        c.text(words, 0.0, y, 24.0, 1.0);
        let _ = write!(c.out, "<g transform=\"translate({},{}) scale({k})\">{picture}</g>", round(-vb[0] * k), round(y + 30.0 - vb[1] * k));
        (right, bottom) = (right.max(vb[2] * k), y + 30.0 + vb[3] * k);
    }

    // the strength of every formation, those under it indented under it
    let rows: Vec<usize> = (0..units.len()).filter(|&i| leads(units, i)).collect();
    if let Some(shallow) = rows.iter().map(|&i| units[i].0).min() {
        // the rows share a limit on kinds: 40 in each of 500 rows took a browser 16 seconds
        let most = (2000 / rows.len()).max(1);
        let mut cells: Vec<[Vec<String>; 4]> = rows
            .iter()
            .map(|&i| {
                let get = units[i].1;
                let name = get("name").trim().to_string();
                let staff = count_of(&get("hqcount")).map(|_| strength(&get("hqcount")));
                let hq: Vec<String> = staff.into_iter().chain([listed(&kit_of(&get("hqkit")), most)]).filter(|t| !t.is_empty()).collect();
                [if name.is_empty() { vec![describe(get)] } else { lines(&name, hand, false) }, vec![tallies[i].pers()], wrap(&hq.join(", "), &width, 600.0), vec![]]
            })
            .collect();
        let indent = |r: usize| (units[rows[r]].0 - shallow) as f64 * 24.0;
        let mut cols = HEADS.map(&width);
        for (r, cell) in cells.iter().enumerate() {
            for (k, lines) in cell.iter().enumerate() {
                for line in lines {
                    cols[k] = cols[k].max(width(line) + if k == 0 { indent(r) } else { 0.0 });
                }
            }
        }
        let at = [0.0, cols[0] + 48.0, cols[0] + cols[1] + 96.0, cols[0] + cols[1] + cols[2] + 144.0];
        // the equipment takes the rest of the key's width, or 900 at the least
        for (cell, &i) in cells.iter_mut().zip(&rows) {
            cell[3] = wrap(&listed(&tallies[i].kit, most), &width, (wide - at[3]).max(900.0));
            cols[3] = cell[3].iter().map(|l| width(l)).fold(cols[3], f64::max);
        }
        let end = at[3] + cols[3];
        // the strength stands to the right of its column, as figures do
        let place = |k: usize| if k == 1 { (at[1] + cols[1], -1.0) } else { (at[k], 1.0) };
        let mut y = bottom + 60.0;
        c.text("Strength", 0.0, y, 24.0, 1.0);
        y += 44.0;
        for (k, head) in HEADS.iter().enumerate() {
            c.text(head, place(k).0, y, 20.0, place(k).1);
        }
        c.ink = look.line;
        c.stroke(&format!("M0,{} L{},{}", y + 22.0, round(end), y + 22.0), 1.0, 0.0, 0.0, 2.0, "");
        c.ink = look.ink;
        y += 50.0;
        for (r, cell) in cells.iter().enumerate() {
            for (k, lines) in cell.iter().enumerate() {
                for (m, line) in lines.iter().enumerate() {
                    write_long(&mut c, line, place(k).0 + if k == 0 { indent(r) } else { 0.0 }, y + m as f64 * 26.0, place(k).1);
                }
            }
            y += cell.iter().map(Vec::len).max().unwrap_or(1).max(1) as f64 * 26.0 + 12.0;
        }
        (right, bottom) = (right.max(end), y - 28.0);
    }
    (c.out, right.max(c.bb[2]), bottom.max(c.bb[3]))
}

/// How wide a key is drawn in a chart that reaches from `x0` to `x1` and down to `y1`, and its box, as left, top, right and
/// bottom: about a third as wide as the chart, or up to the whole of it, whichever leaves the chart least tall, and of two as
/// tall the narrower. It stands under the right of the chart or under its left, two rows' clear ground below all that is
/// `taken` there and no higher than that below `low`, or under the middle, below everything, if it is wider than the chart.
/// `size` measures a key of a width: only its second and third are read, the width and the height it takes.
pub(crate) fn place(taken: &[[f64; 4]], [x0, x1, y1]: [f64; 3], low: f64, size: impl Fn(f64) -> (String, f64, f64)) -> (f64, [f64; 4]) {
    let floor = |a: f64, b: f64| taken.iter().filter(|t| t[0] < b && t[0] + t[2] > a).map(|t| t[1] + t[3]).fold(low, f64::max) + 2.0 * DROP;
    let tried = [0.35, 0.5, 0.65, 0.8, 1.0].map(|share| {
        let wide = (share * (x1 - x0)).max(1400.0);
        let (_, kw, kh) = size(wide);
        let places = if kw <= x1 - x0 { vec![x1 - kw, x0] } else { vec![(x0 + x1 - kw) / 2.0] };
        let (kx, ky) = places.into_iter().map(|kx| (kx, floor(kx, kx + kw))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((x0, low));
        (wide, [kx, ky, kx + kw, ky + kh])
    });
    tried.into_iter().min_by(|(_, a), (_, b)| a[3].max(y1).total_cmp(&b[3].max(y1)).then((a[2] - a[0]).total_cmp(&(b[2] - b[0])))).unwrap()
}

/// Draws an order-of-battle chart of `units`, each given as its depth and its fields: every mark just
/// as `render` draws it, in a row with the others of its depth, and joined by a line to the unit it is
/// under, in a pattern for how it stands to that unit. An individual is drawn in the mark of its unit. A
/// formation whose strength is not given shows
/// all held under its command, and units attached to a unit or detached from it reinforce or reduce it.
/// A stack that hangs far below the rest of the chart is wrapped into more columns, and the key, if the
/// chart has one, stands in the clear ground at the foot of the chart that leaves it least tall.
/// Returns the SVG document, its width and height, and the box of each mark within it as left, top,
/// width and height, for the page to lay a target over each. The first top unit's export size sets the
/// picture's, and its look the chart's lines and trappings.
pub fn chart(units: &[Unit]) -> (String, [f64; 2], Vec<[f64; 4]>) {
    let top = units[0].1;
    let look = style(top);
    let tallies = tallies(units);
    let shown: Vec<(String, &str)> = (0..units.len()).map(|i| shown(units, &tallies, i)).collect();
    // in a chart with too much text, every label is cut to what one line is drawn with
    let crowded = crowded(units, &LABELS);
    let gets: Vec<_> = units
        .iter()
        .zip(&shown)
        .map(|(u, (count, adjust))| {
            let get = u.1;
            move |k: &str| match k {
                "count" => count.clone(),
                "adjust" => adjust.to_string(),
                _ if crowded && LABELS.contains(&k) => get(k).trim().chars().take(MAX_TEXT).collect(),
                _ => get(k),
            }
        })
        .collect();
    let drawn: Vec<Unit> = units.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
    // the units with marks of their own, all but the individuals, and in each one's mark the individuals in it
    let person: Vec<bool> = (0..units.len()).map(|i| embedded(units, i)).collect();
    let own: Vec<usize> = (0..units.len()).filter(|&i| !person[i]).collect();
    let n = own.len();
    let held = |i: usize| under(units, i).filter(|&j| person[j]);
    let marks: Vec<(String, Vec<[f64; 4]>, f64)> = own.iter().map(|&i| carry(drawn[i].1, &held(i).map(|j| drawn[j].1).collect::<Vec<_>>())).collect();
    // each mark's real size is the viewBox of its own drawing
    let shapes: Vec<(usize, [f64; 4])> = own.iter().zip(&marks).map(|(&i, m)| (units[i].0, viewbox(&m.0))).collect();
    // the units under each unit as it or the chart lays them out, one alone straight below, else the lowest level in columns
    let ways: Vec<&str> = own.iter().map(|&i| knob(units[i].1, "layout", knob(top, "flow", "", LAYOUTS), LAYOUTS)).collect();
    let column = |i: usize| match ways[i] {
        "" => stacked(&shapes, i),
        way => way == "vertical" && under(&shapes, i).nth(1).is_some(),
    };
    let mut columns: Vec<usize> = (0..n).map(|i| usize::from(column(i))).collect();
    let mut spots = layout(&shapes, &columns);
    // the lowest stack, wrapped one more column at a time while it hangs more than BALANCE of its own marks below all else;
    // a column that was asked for stays one
    loop {
        let foot = |i: usize| spots[i].1 + shapes[i].1[1] + shapes[i].1[3];
        let stack = |p: usize| p + 1..p + 1 + under(&shapes, p).count();
        let deepest = |p: usize| stack(p).map(foot).fold(f64::MIN, f64::max);
        let Some(p) = (0..n).filter(|&p| columns[p] > 0 && ways[p].is_empty()).max_by(|&a, &b| deepest(a).total_cmp(&deepest(b))) else { break };
        let rest = (0..n).filter(|i| !stack(p).contains(i)).map(foot).fold(f64::MIN, f64::max);
        let pitch = stack(p).map(|j| shapes[j].1[3] + DROP).sum::<f64>() / stack(p).len() as f64;
        if columns[p] >= stack(p).len() || deepest(p) - rest <= BALANCE * pitch {
            break;
        }
        columns[p] += 1;
        spots = layout(&shapes, &columns);
    }
    // how high a row reaches: the lines to it turn halfway up the clear ground above it
    let head = |row: (usize, usize)| shapes.iter().zip(&spots).filter(|(_, at)| at.3 == row).map(|(s, at)| at.1 + s.1[1]).fold(f64::MAX, f64::min);

    // the lines to the units under each, by how they stand to it, and the ground each line takes
    let (mut lines, mut body, mut boxes, mut taken) = (<[String; 4]>::default(), String::new(), vec![[0.0; 4]; units.len()], vec![]);
    for (i, (mark, individuals, _)) in marks.iter().enumerate() {
        let ((x, y, spine, row), b) = (spots[i], shapes[i].1);
        for (j, b) in std::iter::once((own[i], b)).chain(held(own[i]).zip(individuals.iter().copied())) {
            boxes[j] = [x + b[0], y + b[1], b[2], b[3]];
        }
        let _ = write!(body, "<g transform=\"translate({},{})\">{}</g>", round(x), round(y), content(mark));
        if let Some(p) = over(&shapes, i) {
            // From the foot of the frame above down, across, and down to a little above this mark. The line
            // stops as far short of the mark's paint as size marks stand off their frame (9, and the viewBox
            // keeps 4 of it): a line that touched an upright size bar would swallow it. The marks are drawn
            // over the lines, so a line is hidden where it runs behind anything of the mark above, and a pole
            // or an arrow stem that lies along it shows in its own darker ink. A mark hung in a stack is
            // reached the long way: across to the stack's line, down it, and across in the clear ground
            // above the mark. Every line under a unit starts at the same foot, so their patterns keep step.
            let (mut turn, foot) = (round(head(row) - DROP / 2.0), round(spots[p].1 + marks[p].2));
            let to = &mut lines[relation(units, own[i])];
            let (from, x) = (round(spots[p].0 + 100.0), round(x + 100.0));
            let _ = write!(to, "M{from},{foot} L{from},{turn} ");
            let mut west = from.min(x);
            if let Some(s) = spine.map(round) {
                let low = round(y + b[1] - DROP / 2.0);
                let _ = write!(to, "L{s},{turn} L{s},{low} ");
                (turn, west) = (low, west.min(s));
            }
            let _ = write!(to, "L{x},{turn} L{x},{} ", round(y + b[1] - 5.0));
            taken.push([west - 6.0, foot, from.max(x) - west + 12.0, y + b[1] - 5.0 - foot]);
        }
    }
    let (colour, paper, patterns) = (look.line, look.paper, patterns(knob(top, "lines", look.lines, imperial::LINES)));
    // The lines to units not a unit's own go first, the detached lowest, and the lines to its own last.
    // Where a line shares its way with one drawn before, as down to the units beside it or down a stack's
    // line, it is drawn over that one on a strip of the paper, so the way shows in its own pattern alone.
    let (mut wires, mut under_it) = (String::new(), false);
    let broad = (1..4).any(|k| patterns[k] == "double" && !lines[k].is_empty());
    for k in [3, 2, 1, 0] {
        let d = lines[k].trim_end();
        if d.is_empty() {
            continue;
        }
        if under_it {
            wires += &wire(d, paper, if broad { "broad" } else { "strip" }, paper);
        }
        wires += &wire(d, colour, patterns[k], paper);
        under_it = true;
    }

    // a stack's line can run left of every mark: the widest pattern, barbed wire, reaches 6 either side of it
    let left = spots.iter().filter_map(|s| s.2).fold(f64::MAX, |m, s| m.min(s - 6.0));
    let (mut x0, y0) = boxes.iter().fold((left, f64::MAX), |m, b| (m.0.min(b[0]), m.1.min(b[1])));
    let (mut x1, mut y1) = boxes.iter().fold((f64::MIN, f64::MIN), |m, b| (m.0.max(b[0] + b[2]), m.1.max(b[1] + b[3])));
    // images alone have nothing to explain, but may have strengths to list
    let legend = (top("legend") == "1").then(|| legend(&drawn, look)).filter(|l| !l.0.is_empty() || (0..drawn.len()).any(|i| leads(&drawn, i)));
    if let Some((items, reading)) = legend {
        taken.extend(boxes.iter().copied());
        let key_at = |wide: f64, dry: bool| key(&drawn, &tallies, look, (&items, reading.as_ref()), wide, dry);
        // each width is only measured, and the one chosen drawn
        let (wide, [kx, ky, right, foot]) = place(&taken, [x0, x1, y1], boxes[0][1] + boxes[0][3], |wide| key_at(wide, true));
        let _ = write!(body, "<g transform=\"translate({},{})\">{}</g>", round(kx), round(ky), key_at(wide, false).0);
        (x0, x1, y1) = (x0.min(kx), x1.max(right), y1.max(foot));
    }
    let mut c = Canvas { out: String::new(), bb: [x0, y0, x1, y1], ink: look.ink, hand: hand(top, true), dry: false };
    let m = decorate(&mut c, top, look);
    let [x0, y0, x1, y1] = [c.bb[0] - m, c.bb[1] - m, c.bb[2] + m, c.bb[3] + m];
    let (w, h) = (x1 - x0, y1 - y0);
    for b in &mut boxes {
        (b[0], b[1]) = (b[0] - x0, b[1] - y0);
    }
    (document([x0, y0, w, h], scale(top), &esc(&describe_chart(units)), &(c.out + &wires + &body)), [w, h], boxes)
}

/// One step of building a chart: "add" puts a copy of unit `at` last under it, "sibling" puts one
/// beside it, after it and all that is under it, "twin" puts a copy of it and all under it there, for
/// building companies alike, "cut" removes it with all that is under it. Returns the unit to
/// edit next. What is put beside a top unit is one more. The last top unit stays, a full chart takes no
/// more, and anything else that cannot be done is left undone.
pub fn edit<T: Clone>(units: &mut Vec<(usize, T)>, at: usize, what: &str) -> usize {
    let (depth, stop) = (units[at].0, branch(units, at));
    match what {
        "add" if units.len() < MAX_UNITS => {
            units.insert(stop, (depth + 1, units[at].1.clone()));
            stop
        }
        "sibling" if units.len() < MAX_UNITS => {
            units.insert(stop, (depth, units[at].1.clone()));
            stop
        }
        "twin" if units.len() + stop - at <= MAX_UNITS => {
            let copy = units[at..stop].to_vec();
            units.splice(stop..stop, copy);
            stop
        }
        "cut" if stop - at < units.len() => {
            units.drain(at..stop);
            (0..at).rev().find(|&p| units[p].0 < depth).unwrap_or(0)
        }
        _ => at,
    }
}

/// The echelons that a template starts with none of: most platoons have squads and no sections, most battles regiments and
/// no cohorts, and a band is not made up of heroes and monsters.
const SELDOM: [&str; 3] = ["section", "cohort", "lone"];

/// The echelons under `top` in a mode, the largest first, each as (id, label, how many of it a template starts with under
/// each unit above it): three of each of the next two, but for those of `SELDOM`, and none of the rest.
pub fn levels(mode: &str, top: &str) -> Vec<(&'static str, &'static str, usize)> {
    let below: Vec<_> = kit(mode).sizes.iter().rev().skip_while(|s| s.0 != top).skip(1).collect();
    let usual: Vec<&str> = below.iter().map(|s| s.0).filter(|id| !SELDOM.contains(id)).take(2).collect();
    below.iter().map(|s| (s.0, s.1, if usual.contains(&s.0) { 3 } else { 0 })).collect()
}

/// The units of a template, each as its depth and its level: so many of each level as `counts` says, the first at the top and
/// the others under each unit of the level above. A level of none is left out, and those under it go under the level above it.
/// None if they are more than a chart holds.
pub fn template(counts: &[usize]) -> Option<Vec<(usize, usize)>> {
    let mut units: Vec<(usize, usize)> = vec![];
    for (level, &n) in counts.iter().enumerate().rev().filter(|l| *l.1 > 0) {
        let mut unit = vec![(0, level)];
        unit.extend(units.iter().map(|u| (u.0 + 1, u.1)));
        if unit.len().saturating_mul(n) > MAX_UNITS {
            return None;
        }
        units = unit.repeat(n);
    }
    Some(units)
}

/// The unit that unit `at` changes places with to move `left`, or else right: the nearest on that side under the
/// same unit, and for an individual the nearest individual, as it has no place among the units. The same goes for the
/// symbols of a chart.
pub fn neighbour<T>(units: &[(usize, T)], at: usize, left: bool, individual: impl Fn(usize) -> bool) -> Option<usize> {
    let depth = units[at].0;
    let beside = |&j: &usize| units[j].0 == depth && individual(j) == individual(at);
    if left {
        (0..at).rev().take_while(|&j| units[j].0 >= depth).find(beside)
    } else {
        (at + 1..units.len()).take_while(|&j| units[j].0 >= depth).find(beside)
    }
}

/// Where a unit is moved to: last under another, right before or right after another under the same parent
/// unit, or last of the top units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    Under(usize),
    Before(usize),
    After(usize),
    Top,
}

/// Moves unit `at`, with all that is under it, to `to`, and returns its new place. A unit cannot go under or
/// beside itself or a unit under it, and is left where it is.
pub fn assign<T>(units: &mut Vec<(usize, T)>, at: usize, to: Spot) -> usize {
    let stop = branch(units, at);
    let (by, spot, depth) = match to {
        Spot::Under(u) => (u, branch(units, u), units[u].0 + 1),
        Spot::Before(u) => (u, u, units[u].0),
        Spot::After(u) => (u, branch(units, u), units[u].0),
        Spot::Top => (units.len(), units.len(), 0),
    };
    if (at..stop).contains(&by) {
        return at;
    }
    let was = units[at].0;
    let moved: Vec<_> = units.drain(at..stop).collect();
    let new = if spot > at { spot + at - stop } else { spot };
    units.splice(new..new, moved.into_iter().map(|(d, unit)| (d - was + depth, unit)));
    new
}

/// Of the units `to`, the nearest to unit `at`: one under the same unit before one further off, and the first of
/// those as near. Symbols can stand for the identical units of several formations, and a unit that is dragged from
/// one symbol to another so stays in its formation.
fn nearest<T>(units: &[(usize, T)], at: usize, to: &[usize]) -> usize {
    let among = |all: std::ops::Range<usize>| to.iter().copied().find(|t| all.contains(t));
    std::iter::successors(over(units, at), |&p| over(units, p)).find_map(|p| among(p..branch(units, p))).unwrap_or(to[0])
}

/// Where each of the units `moved` goes when the symbol that stands for them is dropped on the one that stands for
/// the units `to`, under it or on one of its sides, as `aim` says.
pub fn spots<T>(units: &[(usize, T)], moved: &[usize], to: &[usize], side: &str) -> Vec<(usize, Spot)> {
    let spot = |&i: &usize| {
        let by = nearest(units, i, to);
        // beside it is beside all of them that it stands among
        let mut row = to.iter().copied().filter(|&t| over(units, t) == over(units, by));
        (i, match side {
            "under" => Spot::Under(by),
            "left" | "top" => Spot::Before(row.next().unwrap_or(by)),
            _ => Spot::After(row.last().unwrap_or(by)),
        })
    };
    moved.iter().map(spot).collect()
}

/// Moves units to their spots, both named by their places before any has moved, and those with the same spot one
/// after another. Returns the chart's new order: the depth of each unit, and the place it had.
fn reorder<T>(units: &[(usize, T)], moved: &[(usize, Spot)]) -> Vec<(usize, usize)> {
    let mut order: Vec<(usize, usize)> = units.iter().enumerate().map(|(i, u)| (u.0, i)).collect();
    for (k, &(unit, spot)) in moved.iter().enumerate() {
        let now = |i: usize| order.iter().position(|o| o.1 == i).unwrap_or(0);
        let to = match spot {
            _ if k > 0 && moved[k - 1].1 == spot => Spot::After(now(moved[k - 1].0)),
            Spot::Under(u) => Spot::Under(now(u)),
            Spot::Before(u) => Spot::Before(now(u)),
            Spot::After(u) => Spot::After(now(u)),
            Spot::Top => Spot::Top,
        };
        let from = now(unit);
        assign(&mut order, from, to);
    }
    order
}

/// Moves units to their spots, every unit still attached to the unit it was attached to. Returns the chart's new order: the
/// depth of each unit, the place it had, and what its `attachedto` field now says, blank if that names no unit. Or says why
/// they stay: another unit would have the name of one that a unit is attached to, and be taken for it, or that one would be
/// an individual, which no unit is attached to.
pub fn reassign(units: &[Unit], moved: &[(usize, Spot)]) -> Result<Vec<(usize, usize, String)>, String> {
    let (was, order) = (hosts(units), reorder(units, moved));
    let list: Vec<Unit> = order.iter().map(|&(depth, i)| (depth, units[i].1)).collect();
    let hosts: Vec<Option<usize>> = order.iter().map(|o| was[o.1].and_then(|host| order.iter().position(|o| o.1 == host))).collect();
    let (designations, addresses) = (designations(&list), addresses(&list, &hosts));
    for (i, host) in hosts.iter().enumerate().filter_map(|(i, host)| Some((i, (*host)?))) {
        if embedded(&list, host) {
            let name = who(list[host].1);
            return Err(format!("Not moved. {} is attached to {name}, which would become an embedded individual. Change the command relationship of {name} first.", who(list[i].1)));
        }
        // one that is now under the unit attached to it is named by nothing, which `checks` lists
        if meant(&list, &designations, i, &addresses[i]).first().is_some_and(|&now| now != host) {
            return Err(format!("Not moved. Two units there would have the designation \"{}\", and {} is attached to one of them. Rename one of them first.", who(list[host].1), who(list[i].1)));
        }
    }
    Ok(order.into_iter().zip(addresses).map(|((depth, i), to)| (depth, i, to)).collect())
}

/// What the `attachedto` field of each of the units `moved` says when the symbol that stands for them is dropped on the one
/// for the units `to` on the deployment chart. Each is attached to the nearest of those, as that chart draws them, and to
/// none if that is the unit it is assigned to. Or says why they can't be.
pub fn attach(units: &[Unit], moved: &[usize], to: &[usize]) -> Result<Vec<(usize, String)>, &'static str> {
    let view = deployed(units, hosts(units)).0;
    let place = |i: usize| view.iter().position(|v| v.1 == i).unwrap_or(0);
    let (places, mut hosts) = (to.iter().map(|&i| place(i)).collect::<Vec<_>>(), vec![None; units.len()]);
    for &i in moved {
        hosts[i] = Some(view[nearest(&view, place(i), &places)].1);
    }
    let (designations, addresses) = (designations(units), addresses(units, &hosts));
    let says = |&i: &usize| match hosts[i] {
        host if host == over(units, i) => Ok((i, String::new())),
        Some(host) if (i..branch(units, i)).contains(&host) => Err("Not attached. A unit can't be attached to one of its subordinates."),
        Some(host) if meant(units, &designations, i, &addresses[i]) == [host] => Ok((i, addresses[i].clone())),
        _ => Err("Not attached. The unit you dropped it on needs a designation that no other unit has."),
    };
    moved.iter().map(says).collect()
}

/// A symbol of a chart that is laid out, for units to be dragged over it: its box, whether it is an individual,
/// and the identical units it stands for, in the order of the chart as it is kept.
pub struct Laid {
    pub rect: [f64; 4],
    pub individual: bool,
    pub units: Vec<usize>,
}

/// Where the units `moved` go if they are dropped on the chart at (x, y): the symbol there, and "under" it or on one of
/// its sides, "left", "right", "top" or "bottom", as the units it is among stand. A symbol takes a drop in half the
/// clear ground round it as well, so no two take the same one. They only go under a symbol where that is all that is
/// asked, `onto`, as it is for an individual. Nothing goes under an individual, under itself or under the symbol it is
/// under already. Units dragged on the other view's chart may be hidden on this one, and those can go to any symbol.
pub fn aim(laid: &[(usize, Laid)], moved: &[usize], (x, y): (f64, f64), onto: bool) -> Option<(usize, &'static str)> {
    let ground = |i: usize| {
        let [left, top, w, h] = laid[i].1.rect;
        [left - GAP / 2.0, top - DROP / 2.0, w + GAP, h + DROP]
    };
    let units = || (0..laid.len()).filter(|&i| !laid[i].1.individual);
    let at = units().find(|&i| {
        let [left, top, w, h] = ground(i);
        (left..left + w).contains(&x) && (top..top + h).contains(&y)
    })?;
    let from = |unit: &usize| (0..laid.len()).find(|&i| laid[i].1.units.contains(unit));
    if moved.iter().filter_map(from).any(|i| (i..branch(laid, i)).contains(&at)) {
        return None;
    }
    let under = Some((at, "under")).filter(|_| !moved.iter().all(|unit| from(unit).is_some_and(|i| over(laid, i) == Some(at))));
    if onto {
        return under;
    }
    // units under the same one that stand one above the other are in a column, unless one is a partner on a tree, who stands
    // beside the person above
    let ([left, top, w, h], [x0, _, wide, _]) = (ground(at), laid[at].1.rect);
    let level = |j: usize| over(laid, j).is_some_and(|p| laid[j].1.rect[1] < laid[p].1.rect[1] + laid[p].1.rect[3]);
    let beside = |&j: &usize| j != at && laid[j].0 == laid[at].0 && over(laid, j) == over(laid, at) && !level(j);
    let column = units().filter(beside).any(|j| laid[j].1.rect[0] < x0 + wide && x0 < laid[j].1.rect[0] + laid[j].1.rect[2]);
    let (along, sides) = if column { ((y - top) / h, ["top", "bottom"]) } else { ((x - left) / w, ["left", "right"]) };
    if along < 0.25 { Some((at, sides[0])) } else if along < 0.75 { under } else { Some((at, sides[1])) }
}

/// A chart as a link keeps it: the first unit's fields just as a link to a single mark has them, then
/// every other unit as `&sub=`, its depth, and its own fields. The address keeps it packed.
pub fn to_link(units: &[(usize, String)]) -> String {
    units.iter().enumerate().map(|(i, u)| if i == 0 { u.1.clone() } else { format!("&sub={}&{}", u.0, u.1) }).collect()
}

/// Reads a link back into a chart, so a link to a single mark is a chart of one. Whatever depths it
/// claims, no unit is let stand more than one step below the unit before it, and however long it is, no
/// more units are read than a chart holds. A link from before units stood
/// in relations to the unit above ticked a box for an attached one, and is read as the relation.
pub fn from_link(link: &str) -> Vec<(usize, String)> {
    let mut units: Vec<(usize, String)> = vec![];
    for part in link.split("&sub=").take(MAX_UNITS) {
        let (depth, fields) = match units.last() {
            None => (0, part),
            Some(before) => {
                let (depth, fields) = part.split_once('&').unwrap_or((part, ""));
                (depth.parse().unwrap_or(1).min(before.0 + 1), fields)
            }
        };
        let fields: Vec<&str> = fields.split('&').map(|f| if f == "attached=1" { "relation=attached" } else { f }).collect();
        units.push((depth, fields.join("&")));
    }
    units
}

/// Every value of a link's `DEVICES` fields, the only ones that wear a picture, as the link writes it,
/// given to `to`, which returns a new value written so, or none to leave it. Nothing else of the link
/// is touched: a picture a stranger's file puts in a unit's notes is never kept by the browser.
fn swap(link: &str, to: &mut dyn FnMut(&str) -> Option<String>) -> String {
    let fields: Vec<String> = link.split('&').map(|f| f.split_once('=').filter(|(k, _)| DEVICES.contains(k)).and_then(|(k, v)| Some(format!("{k}={}", to(v)?))).unwrap_or_else(|| f.into())).collect();
    fields.join("&")
}

/// The fields of a unit as a link writes them, each with its value, read as a browser reads them.
pub fn fields(link: &str) -> Vec<(String, String)> {
    link.split('&').filter(|f| !f.is_empty()).map(|f| f.split_once('=').unwrap_or((f, ""))).map(|(k, v)| (unescape(k), unescape(v))).collect()
}

/// A value as a link writes it, read: `+` a space, `%` and two hex digits a byte. Bytes that are no text are read as `\u{FFFD}`.
fn unescape(v: &str) -> String {
    let (b, mut out, mut i) = (v.as_bytes(), vec![], 0);
    while let Some(&c) = b.get(i) {
        let hex = |j: usize| b.get(j).and_then(|h| (*h as char).to_digit(16));
        match c {
            b'+' => out.push(b' '),
            b'%' => match (hex(i + 1), hex(i + 2)) {
                (Some(h), Some(l)) => {
                    out.push((h * 16 + l) as u8);
                    i += 2;
                }
                _ => out.push(c),
            },
            _ => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A picture's hash, as 16 hex digits: the name the browser keeps it under.
// shortcut: FNV-1a, not a cryptographic hash; `stow` never writes over a picture kept under the same digits, so a collision only leaves a picture whole in the address.
fn digest(picture: &str) -> String {
    format!("{:016x}", picture.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)))
}

/// A link with each picture its fields hold put away: `keep` is given the picture's digits and the
/// picture, and where it kept it, the value becomes `picture:` and the digits. Where it could not
/// (no storage, or none to spare), the picture stays, so a link is long sooner than broken.
pub fn stow(link: &str, keep: &mut dyn FnMut(&str, &str) -> bool) -> String {
    let mut put = |v: &str| {
        let v = unescape(v);
        let hex = digest(picture(&v)?);
        keep(&hex, &v).then(|| format!("picture%3A{hex}"))
    };
    // one picture on many units is read, and looked up in the browser, once
    let mut had: Vec<(String, Option<String>)> = vec![];
    swap(link, &mut |v| {
        // a picture is the only value that starts so: the rest are passed by unread
        if !v.starts_with("data") {
            return None;
        }
        if let Some(had) = had.iter().find(|had| had.0 == v) {
            return had.1.clone();
        }
        had.push((v.into(), put(v)));
        had.last()?.1.clone()
    })
}

/// A link with each `picture:` reference its fields hold made its picture again, as `find` gives it
/// by the digits. A reference not found, or found to be no picture, or not the one those digits name,
/// stays a reference, which draws as nothing.
pub fn unstow(link: &str, find: &dyn Fn(&str) -> Option<String>) -> String {
    swap(link, &mut |v| {
        let hex = v.strip_prefix("picture%3A").or_else(|| v.strip_prefix("picture:"))?;
        if hex.len() != 16 || !hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return None;
        }
        let found = find(hex)?;
        let p = picture(&found).filter(|p| digest(p) == hex)?;
        // written as the form writes it, every letter but the safe ones as `%` and two hex digits
        Some(p.bytes().map(|b| if b.is_ascii_alphanumeric() || b"*-._".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect())
    })
}

/// What the fields that never start blank start as, in either mode, each as a link writes it.
const STARTS: &[&str] = &[
    "style=plain", "style=munitorum", "standing=kin", "standing=friend", "stack=1", "status=present", "fill=light", "colour=%23c9a227", "chargecolour=%23f4ecd8", "colour2=%23e0b83c", "pip=star", "scale=100",
];

/// A link without the fields that are as the forms start, nearly all of them blank: a form leaves a field that a link does
/// not name as it starts. What says something by its absence stays: a box that starts ticked, as one not named is cleared,
/// and each unit's folk, as a unit with no field at all is a fresh one.
// shortcut: the starts are written out, not read off the forms, as links already sent rely on them; a test holds the page to them.
pub fn lean(link: &str) -> String {
    // these three start with something in them, so one that is blank was cleared
    let told = |f: &&str| !STARTS.contains(f) && (!f.ends_with('=') || ["legend=", "labels=", "scale="].contains(f));
    link.split('&').filter(told).collect::<Vec<_>>().join("&")
}

/// What a packed link starts with. No field of the forms is named `chart`, so a link from before links
/// were packed, which starts with a field, is read as it stands.
const PACKED: &str = "chart=";

/// The most a packed link may unpack to: more than a chart of 500 units holds without its pictures, its labels full of
/// letters that a link writes in nine, and far short of what a link that unpacked without end would take of a browser's
/// memory. The page writes no link that is longer.
pub const MAX_UNPACKED: usize = 1 << 24;

/// URL-safe base64, which nothing between one browser and another changes in a link.
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// A link as the address keeps it: deflated, in URL-safe base64. A chart's units repeat one another, so
/// its link packs well; a lone mark's gains little.
pub fn pack(link: &str) -> String {
    let mut packed = String::from(PACKED);
    for bytes in miniz_oxide::deflate::compress_to_vec(link.as_bytes(), 9).chunks(3) {
        let n = bytes.iter().fold(0, |n, &b| n << 8 | u32::from(b)) << (8 * (3 - bytes.len()));
        packed.extend((0..=bytes.len()).map(|i| char::from(BASE64[(n >> (18 - 6 * i) & 63) as usize])));
    }
    packed
}

/// A link as `pack` left it, or as it stands when it was never packed. It ends at the first character
/// that is no part of it, as a full stop or a bracket pasted after it. A packed link that is broken, or
/// that unpacks to more than any chart, is no chart at all.
pub fn unpack(link: &str) -> String {
    let Some(packed) = link.strip_prefix(PACKED) else { return link.into() };
    miniz_oxide::inflate::decompress_to_vec_with_limit(&bytes(packed), MAX_UNPACKED).ok().and_then(|text| String::from_utf8(text).ok()).unwrap_or_default()
}

/// What URL-safe base64 holds, up to the first character that is no part of it.
fn bytes(text: &str) -> Vec<u8> {
    let (mut bytes, mut n, mut bits) = (vec![], 0u32, 0);
    for c in text.bytes() {
        let Some(v) = BASE64.iter().position(|&b| b == c) else { break };
        (n, bits) = (n << 6 | v as u32, bits + 6);
        if bits >= 8 {
            bits -= 8;
            bytes.push((n >> bits) as u8);
        }
    }
    bytes
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::HashMap;

    fn mark(pairs: &[(&str, &str)]) -> String {
        let m: HashMap<&str, &str> = pairs.iter().copied().collect();
        render(&|k| m.get(k).copied().unwrap_or("").to_string())
    }

    /// The drawing part must be a single well-formed element with finite numbers and a real size: paths,
    /// and of anything else only a picture as `render` writes one, whose `href` `picture` passes.
    pub(crate) fn check(svg: &str) -> Vec<f64> {
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"), "{svg}");
        let drawing = svg.split("</title>").nth(1).expect("title");
        let mut images = 0;
        let mut bare = drawing.to_string();
        for image in drawing.split("<image href=\"").skip(1) {
            let (href, rest) = image.split_once('"').unwrap();
            let numbers: Vec<&str> = rest.split('"').skip(1).step_by(2).take(4).collect();
            let written = format!(" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" preserveAspectRatio=\"xMidYMid meet\"/>", numbers[0], numbers[1], numbers[2], numbers[3]);
            assert!(picture(href).is_some() && rest.starts_with(&written) && numbers.iter().all(|n| n.parse::<f64>().is_ok_and(f64::is_finite)), "{svg:.300}");
            // the picture's letters may spell anything, NaN among them
            bare = bare.replacen(href, "", 1);
            images += 1;
        }
        assert!(!bare.contains("NaN") && !bare.contains("inf"), "{svg}");
        assert_eq!(drawing.matches('<').count(), drawing.matches("<path d=\"").count() + images + 1, "{svg:.300}");
        let vb: Vec<f64> = svg.split("viewBox=\"").nth(1).unwrap().split('"').next().unwrap().split(' ').map(|v| v.parse().unwrap()).collect();
        assert!(vb.len() == 4 && vb[2] > 100.0 && vb[3] > 80.0, "{svg}");
        vb
    }

    /// The first image of a drawing: its left, its top, its width and its height.
    pub(crate) fn placed(svg: &str) -> [f64; 4] {
        let image = svg.split("<image ").nth(1).unwrap();
        ["x", "y", "width", "height"].map(|k| image.split(&format!(" {k}=\"")).nth(1).unwrap().split('"').next().unwrap().parse().unwrap())
    }

    pub(crate) type Path<'a> = (&'a str, Vec<(Vec<(f64, f64)>, bool)>);

    /// Every path of a drawing: the attributes after `d`, and its subpaths as (points, closed).
    pub(crate) fn paths(svg: &str) -> Vec<Path<'_>> {
        fn path(part: &str) -> Path<'_> {
            let (d, rest) = part.split_once('"').unwrap();
            let mut subs: Vec<(Vec<(f64, f64)>, bool)> = vec![];
            for tok in d.split(' ') {
                if tok == "Z" {
                    subs.last_mut().unwrap().1 = true;
                } else {
                    let (x, y) = tok[1..].split_once(',').unwrap();
                    if tok.starts_with('M') {
                        subs.push((vec![], false));
                    }
                    subs.last_mut().unwrap().0.push((x.parse().unwrap(), y.parse().unwrap()));
                }
            }
            (rest.split("/>").next().unwrap(), subs)
        }
        svg.split("<path d=\"").skip(1).map(path).collect()
    }

    /// How far the paint of a drawing reaches, as left, top, right, bottom: its points and half the
    /// stroke width around them, plus the tips of the mitred corners of its first `tipped` paths.
    fn painted(svg: &str, tipped: usize) -> [f64; 4] {
        let mut e = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        let mut grow = |x: f64, y: f64, r: f64| e = [e[0].min(x - r), e[1].min(y - r), e[2].max(x + r), e[3].max(y + r)];
        let unit = |v: (f64, f64)| (v.0 / v.0.hypot(v.1), v.1 / v.0.hypot(v.1));
        for (nth, (attrs, subs)) in paths(svg).into_iter().enumerate() {
            let hw = attrs.split("stroke-width=\"").nth(1).map_or(0.0, |w| w.split('"').next().unwrap().parse::<f64>().unwrap() / 2.0);
            for (pts, closed) in subs {
                let n = pts.len();
                for i in 0..n {
                    grow(pts[i].0, pts[i].1, hw);
                    if nth >= tipped || hw == 0.0 || attrs.contains("bevel") || (!closed && (i == 0 || i == n - 1)) {
                        continue;
                    }
                    let (a, p, b) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
                    let (d1, d2) = (unit((p.0 - a.0, p.1 - a.1)), unit((b.0 - p.0, b.1 - p.1)));
                    // the tip of a mitred corner lies this many half-widths out along the outer bisector
                    let ratio = 1.0 / ((1.0 + d1.0 * d2.0 + d1.1 * d2.1) / 2.0).sqrt();
                    let out = (d1.0 - d2.0, d1.1 - d2.1);
                    if out.0.hypot(out.1) > 1e-9 && ratio <= 4.0 {
                        grow(p.0 + unit(out).0 * hw * ratio, p.1 + unit(out).1 * hw * ratio, 0.0);
                    }
                }
            }
        }
        e
    }

    pub(crate) fn inside(outline: &[(f64, f64)], p: (f64, f64)) -> bool {
        let mut hit = false;
        for (i, a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                hit = !hit;
            }
        }
        hit
    }

    /// A badge of a solid and a stroke, wider than tall, for the tests to wear.
    const BADGE: &str = "M0,0 L40,0 L40,30 L20,48 L0,30 Z M8,8 L32,8 L20,24";

    /// The picture is cut to fit what is painted, and nothing drawn around a frame lands inside one,
    /// on every frame, stacked or not, with and without the banner pole.
    #[test]
    fn layout_holds() {
        let labels = [("labels", "1"), ("name", "Ironguard"), ("throng", "3rd Throng"), ("count", "1,250"), ("sighted", "Dawn"), ("location", "East gate"), ("wargear", "Great axes"), ("commander", "Thane Borri"), ("notes", "Oath-sworn")];
        let mut extras = vec![labels.to_vec(), vec![("feint", "1")], vec![("adjust", "both")], vec![("warband", "1"), ("size", "army")]];
        // the sizes of both modes: a mode draws nothing for the other's
        extras.extend(["lone", "troop", "cohort", "alliance", "team", "platoon", "theatre"].map(|s| vec![("size", s)]));
        extras.extend(["0", "30", "90", "180", "225", "330"].map(|d| vec![("direction", d)]));
        // the rims, which reach further out than the plain line, and a livery drawn between a frame's fill and its rim
        extras.extend([vec![("rim", "heavy")], vec![("rim", "double")], vec![("livery", "quarterly"), ("hatch", "crossed"), ("rim", "double"), ("colour2", "#123456")]]);
        // a unit's own words: an echelon written out, alone and under a chevron and a strength, the motto and the
        // deeds under the labels on two lines, and the labels in the letterings that are no mode's own
        // and its badge under the last of them, whose ground is proven with theirs
        let words = [&labels[..], &[("motto", "Stone remembers all"), ("deeds", "Hollow Pass, the Black Ford"), ("badge", BADGE)]].concat();
        let long = [("wrap", "1"), ("name", "Ironguard of the Eastern Gate"), ("wargear", "Great axes and crossbows"), ("commander", "Thane Borri Stonefist"), ("throng", "3rd Throng of the Hold"), ("notes", "Oath-sworn to the High King"), ("motto", "Stone remembers what the hills forget"), ("deeds", "Hollow Pass, the Black Ford, Karak Varn")];
        let wrapped = [&words[..], &long[..]].concat();
        extras.extend([vec![("sizetext", "REGT")], vec![("sizetext", "WWWWWW"), ("feint", "1"), ("labels", "1"), ("count", "1,250")], wrapped.clone()]);
        extras.extend(["military", "stonecraft", "grenze", "norse"].map(|h| [&labels[..], &[("hand", h)]].concat()));
        // and wrapped in the blackletter, whose small letters reach under the line
        extras.push([&wrapped[..], &[("hand", "grenze")]].concat());
        // its badge in every place it takes: beside the frame's middle with nothing on the right, the (+) mark
        // drawn or not, then straight under each of the right-hand labels when it is the last drawn, and beside
        // the middle again in the display that hides them all
        let right = ["commander", "notes", "throng", "motto"].map(|key| vec![("labels", "1"), (key, "Stone remembers all"), ("badge", BADGE)]);
        let badges: Vec<Vec<(&str, &str)>> = [vec![("badge", BADGE)], vec![("adjust", "both"), ("badge", BADGE)]].into_iter().chain(right).collect();
        extras.extend(badges.iter().cloned());
        extras.push([&words[..], &[("display", "names")]].concat());
        // and ten honours of every kind of both modes alone, or under all that stacks over them (the bracket first,
        // whose legs stand on the outline)
        for pip in ["star", "rune", "notch", "skull"] {
            extras.extend([vec![("pips", "10"), ("pip", pip)], vec![("warband", "1"), ("pips", "10"), ("pip", pip), ("size", "alliance"), ("feint", "1"), ("labels", "1"), ("count", "1,250")]]);
        }
        extras.push(vec![("warband", "1"), ("pips", "1"), ("sizetext", "WWWWWW")]);
        // every frame: the fantasy folk, the 40k services, and the NATO frames a look shapes by standing
        let mut looks: Vec<(&str, Vec<(&str, &str)>)> = FRAMES.iter().map(|f| (f.id, vec![("folk", f.id), ("icon", "foot")])).collect();
        looks.extend(imperial::SERVICES.iter().map(|f| (f.id, vec![("mode", "40k"), ("folk", f.id), ("icon", "infantry")])));
        looks.extend(imperial::STANDINGS.iter().map(|s| (s.0, vec![("mode", "40k"), ("style", "app6"), ("standing", s.0), ("icon", "infantry")])));
        for (id, look) in &looks {
            // Honours stand a clear gap over every size mark of the mode, one alone among them, so that no honour
            // joins the mark under it into one sign: an arrow, a wand, a !. Measured paint to paint, a stroke's
            // half width counted all round its points.
            let reach = |svg: &str, not: &[Path]| {
                paths(svg).into_iter().filter(|p| !not.contains(p)).fold((f64::MAX, f64::MIN), |e, (attrs, subs)| {
                    let r = attrs.split("stroke-width=\"").nth(1).map_or(0.0, |w| w.split('"').next().unwrap().parse::<f64>().unwrap() / 2.0);
                    subs.iter().flat_map(|s| &s.0).fold(e, |e, p| (e.0.min(p.1 - r), e.1.max(p.1 + r)))
                })
            };
            let pips = if look.contains(&("mode", "40k")) { imperial::PIPS } else { PIPS };
            let sizes = if look.contains(&("mode", "40k")) { imperial::SIZES } else { SIZES };
            let bare = mark(look);
            let bare = paths(&bare);
            for size in sizes {
                let sized = mark(&[&look[..], &[("size", size.0)]].concat());
                let marks = reach(&sized, &bare);
                let sized = paths(&sized);
                for pip in pips {
                    for n in ["1", "10"] {
                        let honours = reach(&mark(&[&look[..], &[("size", size.0), ("pips", n), ("pip", pip.id)]].concat()), &sized);
                        assert!(marks.0 - honours.1 >= 14.0, "{id} {} under {n} {}: {honours:?} over {marks:?}", size.0, pip.id);
                    }
                }
            }
            for (stack, command) in [("1", ""), ("1", "1"), ("2", ""), ("4", ""), ("4", "1")] {
                let base = [&look[..], &[("stack", stack), ("command", command), ("status", "expected")]].concat();
                let plain = mark(&base);
                let plain = paths(&plain);
                let frames: Vec<&Vec<(f64, f64)>> = plain.iter().take(stack.parse().unwrap()).map(|p| &p.1[0].0).collect();
                // how far each reaches, so that a point well clear of it is not asked whether it lies inside
                let spans: Vec<[f64; 4]> = frames.iter().map(|f| f.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |e, p| [e[0].min(p.0), e[1].min(p.1), e[2].max(p.0), e[3].max(p.1)])).collect();
                for extra in &extras {
                    let svg = mark(&[&base[..], extra].concat());
                    // a livery or a rim draws each frame in several paths: as many as a bare frame wearing it has
                    let own = extra.iter().any(|e| ["rim", "livery", "hatch"].contains(&e.0));
                    let drawn = if own { stack.parse::<usize>().unwrap() * paths(&mark(&[&look[..], extra, &[("icon", "")]].concat())).len() } else { frames.len() };
                    // the frames are drawn first, and theirs are the corners the picture is cut to fit
                    let (vb, tight, reach) = (check(&svg), painted(&svg, drawn), painted(&svg, usize::MAX));
                    let what = format!("{id} stack {stack} command {command:?} with {extra:?}");
                    // exactly 4 clear of the strokes and of the frame's corners on every side, and no other mitred corner pokes out of the picture
                    for (i, sign) in [(0, -1.0), (1, -1.0), (2, 1.0), (3, 1.0)] {
                        let edge = if i < 2 { vb[i] } else { vb[i - 2] + vb[i] };
                        assert!((edge - tight[i] - sign * 4.0).abs() < 0.02, "{what}: edge {i} is at {edge}, strokes reach {}", tight[i]);
                        assert!((reach[i] - edge) * sign < 0.02, "{what}: edge {i} is at {edge}, a corner reaches {}", reach[i]);
                    }
                    if extra[0].0 == "warband" {
                        continue; // its legs stand on the outline by design
                    }
                    for (attrs, subs) in paths(&svg).into_iter().skip(drawn).filter(|p| !plain.contains(p)) {
                        for (pts, closed) in subs {
                            // a stroke may start on the outline, as the stem of the arrow does, so its first point is let off
                            let pts = &pts[usize::from(attrs.contains("stroke=") && !closed)..];
                            for (i, a) in pts.iter().enumerate() {
                                let b = pts[(i + 1).min(pts.len() - 1)];
                                for t in 0..8 {
                                    let p = (a.0 + (b.0 - a.0) * t as f64 / 8.0, a.1 + (b.1 - a.1) * t as f64 / 8.0);
                                    assert!(!frames.iter().zip(&spans).any(|(f, e)| p.0 > e[0] && p.0 < e[2] && p.1 > e[1] && p.1 < e[3] && inside(f, p)), "{what}: {p:?} is inside a frame");
                                }
                            }
                        }
                    }
                }
                // Every line of words, the motto and the deeds among them, wrapped or not, stands clear of all else
                // drawn around the frame: the stacked copies, the pole, and the arrow at every bearing. The words do
                // not move with the arrow, so their boxes are found once, as all that labels add to a bare mark.
                let bare: Vec<(&str, &str)> = look.iter().copied().filter(|p| p.0 != "icon").chain([("stack", stack), ("command", command)]).collect();
                let half = |attrs: &str| attrs.split("stroke-width=\"").nth(1).map_or(0.0, |w| w.split('"').next().unwrap().parse::<f64>().unwrap() / 2.0);
                let unworded = mark(&bare);
                let unworded = paths(&unworded);
                let sets: Vec<(&Vec<(&str, &str)>, Vec<[f64; 4]>)> = [&words, &wrapped]
                    .into_iter()
                    .chain(&badges)
                    .map(|more| {
                        let svg = mark(&[&bare[..], more].concat());
                        let lines: Vec<[f64; 4]> = paths(&svg)
                            .into_iter()
                            .filter(|p| !unworded.contains(p))
                            .map(|(attrs, subs)| {
                                let r = half(attrs);
                                subs.iter().flat_map(|s| &s.0).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |e, p| [e[0].min(p.0 - r), e[1].min(p.1 - r), e[2].max(p.0 + r), e[3].max(p.1 + r)])
                            })
                            .collect();
                        assert!(lines.len() >= if more.len() > 3 { 9 } else { 1 }, "{id}: {lines:?}");
                        (more, lines)
                    })
                    .collect();
                for deg in (0..360).step_by(5).map(|d| d.to_string()) {
                    let ground = mark(&[&bare[..], &[("direction", deg.as_str())]].concat());
                    let ground = paths(&ground);
                    for (more, lines) in &sets {
                        for (attrs, subs) in &ground {
                            let r = half(attrs);
                            for (pts, closed) in subs {
                                let ends = pts.iter().zip(pts.iter().skip(1).chain(if *closed { &pts[..1] } else { &[] }));
                                for (a, b) in ends {
                                    // where the segment runs through each line's box grown by half its stroke, if it does
                                    let meets = |e: &&[f64; 4]| {
                                        let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
                                        for (p, d, lo, hi) in [(a.0, b.0 - a.0, e[0] - r, e[2] + r), (a.1, b.1 - a.1, e[1] - r, e[3] + r)] {
                                            if d.abs() < 1e-9 {
                                                if p <= lo || p >= hi {
                                                    return false;
                                                }
                                            } else {
                                                let (u, v) = ((lo - p) / d, (hi - p) / d);
                                                (t0, t1) = (t0.max(u.min(v)), t1.min(u.max(v)));
                                            }
                                        }
                                        t0 < t1
                                    };
                                    let hit = lines.iter().find(meets);
                                    assert!(hit.is_none(), "{id} stack {stack} command {command:?} at {deg}: {a:?} to {b:?} meets the words of {more:?} in {hit:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// The page shows the unit types of one category at a time, or of all, and of them those that a few words find.
    #[test]
    fn unit_types_are_sorted_and_found() {
        for mode in ["", "40k"] {
            let mut categories: Vec<&str> = groups(mode, "icon").iter().map(|g| g.2).collect();
            categories.dedup();
            // each unit type is in one category, and no category comes twice, which the page's list would show as two
            let shown: Vec<usize> = categories.iter().map(|c| sift(mode, c, "").into_iter().filter(|s| *s).count()).collect();
            assert_eq!(shown.iter().sum::<usize>(), kit(mode).icons.len(), "{shown:?}");
            assert!(!shown.contains(&0));
        }
        let within = |mode, category, words| kit(mode).icons.iter().zip(sift(mode, category, words)).filter(|f| f.1).map(|f| f.0.label).collect::<Vec<_>>();
        let found = |mode, words| within(mode, "", words);
        assert_eq!(found("40k", "  RUSS leman "), ["Armour (Leman Russ)", "Leman Russ Battle Tank"]);
        assert_eq!(found("40k", "kahl"), ["High K\u{e2}hl", "K\u{e2}hl"]);
        assert_eq!([found("40k", "tau crisis"), found("40k", "t\u{2019}au crisis")], [found("40k", "T'au Crisis"), found("40k", "crisis")]);
        // a heading finds all under it, by the start of its words: "ork" is in no "Field works"
        assert!(found("40k", "nurgle").contains(&"Plaguebearers") && found("40k", "ork").contains(&"Boyz") && !found("40k", "ork").contains(&"Minefield"));
        assert_eq!(found("", "no such thing"), [""; 0]);
        assert_eq!(within("40k", "Common", "russ"), ["Armour (Leman Russ)"]);
        // every force that imperial-forces-categories.md names in bold, or lists as an earlier one, has a unit type. The
        // Chambers Militant are only a list of others
        let file = include_str!("../imperial-forces-categories.md");
        let bold = file.lines().filter_map(|l| l.trim_start().strip_prefix("- **")?.split("**").next());
        let earlier = file.lines().skip_while(|l| !l.starts_with("| ---")).skip(1).filter_map(|l| l.split(['|', ',', '(']).nth(1));
        let missing: Vec<&str> = bold.chain(earlier).filter(|name| *name != "Chambers Militant" && found("40k", name).is_empty()).collect();
        assert!(missing.is_empty(), "no unit type: {missing:?}");
        // with nothing to find, all are shown
        assert!(["", " ", "-"].iter().all(|words| found("", words).len() == ICONS.len()));
    }

    #[test]
    fn every_choice_renders() {
        let frames = [FRAMES, imperial::SERVICES, imperial::APP6].into_iter().flatten().map(|f| f.d);
        let arts = [ICONS, MOD1, MOD2, PIPS, imperial::ICONS, imperial::MOD1, imperial::MOD2, imperial::PIPS].into_iter().flatten().flat_map(|a| [a.span, a.stroke, a.fill]);
        let faces = [VELTHOVEN, BLOCKLETTER, STONECRAFT, GRENZE, NORSE].into_iter().flatten().map(|g| g.2);
        let drawn = frames.chain(arts).chain(FONT.iter().map(|g| g.1)).chain(faces).chain([DOT, RING, WAX]);
        for d in drawn.filter(|d| !d.is_empty()) {
            for tok in d.split(' ') {
                let ok = tok == "Z" || (tok.starts_with(['M', 'L']) && tok[1..].split_once(',').is_some_and(|(x, y)| x.parse::<f64>().is_ok() && y.parse::<f64>().is_ok()));
                assert!(ok, "bad path token {tok:?} in {d:?}");
            }
        }
        // every heading of a picker heads one of its choices, the first its first choice, and they keep the choices' order
        for mode in ["", "40k"] {
            for (name, items) in choices(mode) {
                let at: Option<Vec<usize>> = groups(mode, name).iter().map(|g| items.iter().position(|o| o.0 == g.0)).collect();
                assert!(at.as_ref().is_some_and(|a| a.is_empty() || (a[0] == 0 && a.windows(2).all(|w| w[0] < w[1]))), "{mode:?} {name}: {at:?}");
            }
        }
        // every unit type has an id of its own, as links and files name it by that
        for kit in [&FANTASY, &GRIM] {
            let mut ids: Vec<&str> = kit.icons.iter().map(|a| a.id).collect();
            ids.sort();
            assert!(ids.windows(2).all(|w| w[0] != w[1]), "{:?}", ids.windows(2).find(|w| w[0] == w[1]));
        }
        let busy = [("labels", "1"), ("name", "Ironguard"), ("throng", "3rd Throng"), ("count", "1,250"), ("command", "1"), ("warband", "1"), ("feint", "1"), ("direction", "135"), ("stack", "3"), ("pips", "3")];
        for mode in ["", "40k"] {
            for (name, items) in choices(mode) {
                for (id, _) in items {
                    let mut pairs = busy.to_vec();
                    pairs.extend([("mode", mode), (name, id)]);
                    check(&mark(&pairs));
                }
            }
        }
        // every look of both modes, with every kind of frame and fill, and its own lines, border, crest and seal among its mode's
        for mode in ["40k", ""] {
            let ids = |key: &str| choices(mode).into_iter().find(|c| c.0 == key).map_or(vec![], |c| c.1.into_iter().map(|o| o.0).collect());
            for look in kit(mode).looks {
                let own = [("lines", look.lines), ("border", look.border), ("crest", look.crest), ("seal", look.seal)];
                assert!(own.iter().all(|(key, id)| ids(key).contains(id)), "{}", look.id);
                for (frames, fill) in [("", "light"), ("app6", "none"), ("service", "dark"), ("plain", "custom")] {
                    let svg = mark(&[&busy[..], &[("mode", mode), ("style", look.id), ("frames", frames), ("fill", fill), ("icon", "mechinf"), ("size", "team")]].concat());
                    check(&svg);
                    assert!(svg.contains(look.ink) || look.outline || fill == "none", "{} {frames} {fill}", look.id);
                }
            }
        }
        // a label to the left pushes the drawing's left edge out, and the scale sets the pixel size
        let plain = check(&mark(&[]));
        let named = check(&mark(&[("labels", "1"), ("name", "Ironguard")]));
        assert!(named[0] < plain[0] - 100.0 && named[1] == plain[1]);
        assert!(mark(&[("scale", "200")]).contains(&format!("width=\"{}\"", (plain[2] * 2.0).round())));
        assert_eq!(slug(&describe(&|k| if k == "name" { " Karak & Sons! ".into() } else { String::new() })), "karak-sons");
        // letters that grow when capitalised still fit the frame, and a phone's curly apostrophe is a plain one
        assert_eq!(check(&mark(&[("inscription", "\u{df}\u{df}\u{df}\u{df}\u{df}\u{df}\u{df}\u{df}")])), plain);
        let drawn = |name| mark(&[("labels", "1"), ("name", name)]).split("</title>").nth(1).unwrap().to_string();
        assert_eq!(drawn("Thorek\u{2019}s \u{2013} Own"), drawn("Thorek's - Own"));
        assert_eq!(drawn("Khaz\u{e2}d-d\u{fb}m"), drawn("KHAZAD-DUM"));
        // in every lettering an accented letter, or one that an accent is typed after, is drawn as the plain one, and nothing
        // is drawn for a mark that shows nothing
        let accented = [
            ("ĂĄ", "ăą", "A"), ("ĆĈĊČ", "ćĉċč", "C"), ("ĎĐ", "ďđ", "D"), ("ĔĖĘĚ", "ĕėęě", "E"), ("ĜĞĠĢ", "ĝğġģ", "G"), ("ĤĦ", "ĥħ", "H"),
            ("ĨĬĮİ", "ĩĭįı", "I"), ("Ĵ", "ĵ", "J"), ("Ķ", "ķ", "K"), ("ĹĻĽŁ", "ĺļľł", "L"), ("ŃŅŇ", "ńņň", "N"), ("ŎŐ", "ŏő", "O"), ("ŔŖŘ", "ŕŗř", "R"),
            ("ŚŜŞŠȘ", "śŝşšș", "S"), ("ŢŤŦȚ", "ţťŧț", "T"), ("ŨŬŮŰŲ", "ũŭůűų", "U"), ("Ŵ", "ŵ", "W"), ("Ŷ", "ŷ", "Y"), ("ŹŻŽ", "źżž", "Z"),
        ];
        let hands = [Hand::Pen, Hand::Type(STONECRAFT, true), Hand::Type(VELTHOVEN, false), Hand::Type(BLOCKLETTER, true), Hand::Type(GRENZE, false), Hand::Type(NORSE, true)];
        for hand in hands {
            for (large, small, plain) in accented {
                let letters = large.chars().map(|c| (c, plain.to_string())).chain(small.chars().map(|c| (c, plain.to_lowercase())));
                for (c, plain) in letters {
                    assert_eq!(set(&c.to_string(), hand), set(&plain, hand), "{c}");
                }
            }
            for (name, plain) in [("Dvořák", "Dvorak"), ("Straße", "Strasse"), ("Škoda", "Skoda"), ("Łódź", "Lodz"), ("Erdős", "Erdos"), ("İstanbul", "Istanbul"), ("Cafe\u{301}", "Cafe"), ("Iron\u{ad}\u{200b}\u{200c}\u{200d}guard", "Ironguard")] {
                assert_eq!(set(name, hand), set(plain, hand), "{name}");
                assert!(set(name, hand).0.iter().all(|g| g.0 != UNKNOWN), "{name} has a box");
            }
        }
        check(&mark(&[("labels", "1"), ("name", "\u{200b}"), ("inscription", "\u{ad}"), ("tag1", "\u{301}")]));
        // the marks the renderer writes itself, and the plain forms it turns typed characters into, all have glyphs,
        // and every typeface has a glyph for every letter of the pen, the blackletter for every small letter too,
        // so no label can be written in one lettering only
        for ch in ADJUST.iter().flat_map(|a| a.2.chars()).chain("\"'-".chars()) {
            assert!(FONT.iter().any(|g| g.0 == ch), "the font has no {ch}");
        }
        let has = |face: Face, ch: char| face.iter().any(|g| g.0 == ch && (ch == ' ' || !g.2.is_empty()));
        for ch in FONT.iter().map(|g| g.0).chain([' ']) {
            assert!([VELTHOVEN, BLOCKLETTER, STONECRAFT, GRENZE, NORSE].iter().all(|&face| has(face, ch)), "a typeface has no {ch}");
        }
        assert!(('a'..='z').all(|ch| has(VELTHOVEN, ch) && has(GRENZE, ch)));
        // narrow letters take less room than wide ones, and a space takes some
        for hand in hands {
            let length = |t| set(t, hand).1;
            assert!(length("III") < length("MMM") && length("M M") > length("MM"));
        }
        // the blackletter keeps a title's small letters, the block capitals make every label capitals
        let set_as = |t, face, caps| set(t, Hand::Type(face, caps)).0;
        assert!(set_as("Cadia", VELTHOVEN, false) != set_as("CADIA", VELTHOVEN, false) && set_as("Cadia", BLOCKLETTER, true) == set_as("CADIA", BLOCKLETTER, true));
        assert!(set_as("Altdorf", GRENZE, false) != set_as("ALTDORF", GRENZE, false) && set_as("Karak", NORSE, true) == set_as("KARAK", NORSE, true));
        assert_eq!(set_as("Caf\u{e9}", VELTHOVEN, false), set_as("Cafe", VELTHOVEN, false));
        // the fantasy mode's blackletter stands small enough that in the two lines of a wrapped label, 13 apart
        // for capitals 11 tall, no small letter reaches the small letters of the line under it
        let reach = GRENZE.iter().filter(|g| g.0.is_ascii_lowercase()).flat_map(|g| points(g.2)).fold((f64::MAX, f64::MIN), |r, p| (r.0.min(p.1), r.1.max(p.1)));
        assert!(reach.1 < reach.0 + 13.0 * 6.0 / 11.0, "{reach:?}");
        // the fantasy folk write in carved capitals and the Imperial Guard in its typefaces, unless the chart says
        // otherwise, and a mode has no other's own lettering: the Imperial Guard's is no choice for the fantasy folk
        let named = |more: &[(&str, &str)]| mark(&[&[("labels", "1"), ("name", "Ironguard")], more].concat());
        assert_eq!([named(&[]), named(&[("lettering", "imperial")])], [named(&[("lettering", "stonecraft")]), named(&[("lettering", "stonecraft")])]);
        assert_eq!(named(&[("mode", "40k")]), named(&[("mode", "40k"), ("lettering", "imperial")]));
        // each lettering of the fantasy folk draws a name differently, and the blackletter and the rune-style
        // capitals are theirs alone
        let folk = LETTERINGS.iter().map(|l| named(&[("lettering", l.0)])).collect::<Vec<_>>();
        assert!((0..folk.len()).all(|i| (0..i).all(|j| folk[i] != folk[j])));
        assert!(["grenze", "norse"].iter().all(|l| named(&[("mode", "40k"), ("lettering", l)]) == named(&[("mode", "40k")])));
        let grim = ["imperial", "military", "stonecraft"].map(|l| named(&[("mode", "40k"), ("lettering", l)]));
        assert!(grim[0] != grim[1] && grim[1] != grim[2] && grim[0] != grim[2]);
        // the name is the last thing drawn: with the bevelled pen, or filled in as a typeface's letters
        let pen = |svg: &str| paths(svg).last().unwrap().0.contains("bevel");
        assert_eq!(grim.each_ref().map(|svg| pen(svg)), [false, true, false]);
        assert!(choices("").into_iter().any(|c| c == ("lettering", LETTERINGS.to_vec())));
        // an inscription names the mark in place of the icon it covers
        assert!(mark(&[("folk", "dwarf"), ("icon", "foot"), ("inscription", "Iron")]).contains("<title>Dwarf, Iron</title>"));
        // every word a key may draw has its letters in every lettering: the labels of the tables, and the key's own
        for kit in [&FANTASY, &GRIM] {
            let arts = [kit.icons, kit.mod1, kit.mod2, kit.pips].into_iter().flatten().map(|a| a.label);
            let tables = [kit.standings, STATUSES, RELATIONS].into_iter().flatten().map(|t| t.1).chain(kit.crests.iter().map(|c| c.1));
            let words = arts.chain(tables).chain(kit.frames.iter().map(|f| f.label)).chain(kit.sizes.iter().map(|s| s.1.split_once(' ').unwrap().1));
            // and the words of what a unit makes its own, as the key puts them
            let own = [LIVERIES, RIMS, HATCHES].into_iter().flatten().map(|t| t.1).chain(READS.iter().map(|r| r.1)).chain(OWN).chain([READING, "Livery:", "outline", "hatching", "honours"]);
            for words in words.chain(own).chain(ADJUST.iter().map(|a| a.1)).chain(MARKS).chain(HEADS).chain([ORGANIC, "Key", "Strength", PERS]) {
                let missing: Vec<char> = letters(words, true).into_iter().filter(|&c| c != ' ' && !FONT.iter().any(|g| g.0 == c)).collect();
                assert!(missing.is_empty(), "{words:?} has {missing:?}, which no lettering draws");
            }
        }
    }

    /// A few letters can hold a picture that fills the memory: by its size, under another kind's name, or with its size put
    /// where only a browser finds it.
    #[test]
    fn large_pictures_are_refused() {
        // PNGs of 400 by 400, 400 by 401 and 65537 by 1, and one with a text ahead of its size, which Firefox reads all the
        // same, WebPs of 1 by 1 and 16383 by 16383, a GIF, and JPEGs of 64 by 64, with 4 KB of comment ahead of that, with a
        // byte ahead of it that a browser skips, and with thousands of empty comments
        let jpeg = |ahead: &[u8]| {
            let file = [&[0xFF, 0xD8], ahead, &[0xFF, 0xC0, 0, 11, 8, 0, 64, 0, 64, 1, 1, 0x11, 0, 0, 0, 0]].concat();
            let text: String = file.chunks(3).flat_map(|c| { let n = c.iter().fold(0, |n, b| n << 8 | u32::from(*b)) << (8 * (3 - c.len())); (0..=c.len()).map(move |i| BASE64[(n >> (18 - 6 * i) & 63) as usize] as char) }).collect();
            format!("jpeg;base64,{}", text.replace('-', "+").replace('_', "/"))
        };
        let comment = [&[0xFF, 0xFE, 0x10, 0x02][..], &[0; 4096]].concat();
        let files = [
            ("png;base64,iVBORw0KGgoAAAANSUhEUgAAAZAAAAGQ".into(), true), ("png;base64,iVBORw0KGgoAAAANSUhEUgAAAZAAAAGR".into(), false), ("png;base64,iVBORw0KGgoAAAANSUhEUgABAAEAAAAB".into(), false), ("png;base64,iVBORw0KGgoAAAAIdEVYdAAAAAgAAAAI".into(), false),
            ("webp;base64,UklGRh4AAABXRUJQVlA4TBEAAAAvAAAAAAfQ//73v/+BiOh/AAA=".into(), true), ("webp;base64,UklGRh4AAABXRUJQVlA4TBEAAAAv/r//DwfQ//73v/+BiOh/AAA=".into(), false), ("png;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAAAAAAALAAAAAABAAEAAAICRAEAOw==".into(), false),
            (jpeg(&[]), true), (jpeg(&comment), true), (jpeg(&[0xFF]), false), (jpeg(&[0]), false), (jpeg(&[0xFF, 0xFE, 0, 2].repeat(9000)), false),
        ];
        for (file, drawn) in files {
            assert_eq!(picture(&format!("data:image/{file}")).is_some(), drawn, "{file:.60}");
        }
    }

    #[test]
    fn hostile_input_stays_inert() {
        let svg = mark(&[
            ("labels", "1"),
            ("name", "<script>alert(1)</script>\"'\u{1}\u{c}\u{fffe}"),
            ("inscription", "\u{1F525}\u{e9}<\u{df}"),
            ("fill", "custom"),
            ("colour", "\"><script>"),
            ("folk", "nobody"),
            ("icon", "\"/><script>"),
            ("direction", "1e999"),
            ("scale", "NaN"),
            ("stack", "99"),
            ("count", &"9".repeat(500)),
        ]);
        let vb = check(&svg);
        assert!(!svg.contains("<script") && svg.contains("&lt;script&gt;"), "{svg}");
        assert!(!svg.chars().any(|c| c.is_control() || c == '\u{fffe}'), "XML cannot carry these: {svg:?}");
        assert!(vb[2] < 2000.0, "text is capped: {vb:?}");
        // a livery's colours and choices: a colour that is none is the mark's own, a choice that is none draws
        // nothing, and what its colours stand for, which no mark draws, reaches no mark
        let bad = "\"/><script>\u{1}1e999NaN";
        for key in ["chargecolour", "colour2", "colour", "colourname", "livery", "rim", "hatch", "charge"] {
            for value in [bad, &bad.repeat(300)] {
                let svg = mark(&[("charge", "custom"), ("livery", "perpale"), ("hatch", "upright"), ("fill", "custom"), (key, value)]);
                check(&svg);
                assert!(!svg.contains("<script") && !svg.contains("1e999") && !svg.chars().any(char::is_control), "{key}: {svg}");
            }
        }
        // a unit's own words, its lettering and the chart's names for its echelons, wrapped or not, in every
        // display: drawn as outlines, capped in length, and named in the title only through `esc`
        for key in ["tag1", "tag2", "sizetext", "motto", "deeds", "sizenames", "hand", "wrap", "display"] {
            for value in [bad, &bad.repeat(300), &format!("company={bad}, {bad}=x, =, company")] {
                let get = |k: &str| match k {
                    _ if k == key => value.to_string(),
                    "labels" | "wrap" | "legend" => "1".into(),
                    "size" => "company".into(),
                    "motto" | "deeds" | "name" => "Long enough to wrap onto a second line".into(),
                    _ => String::new(),
                };
                let svg = render(&get);
                let vb = check(&svg);
                assert!(vb[2] < 2000.0 && vb[3] < 1000.0, "{key}: text is capped: {vb:?}");
                let (chart, ..) = chart(&[(0, &get as &dyn Fn(&str) -> String)]);
                for svg in [svg, chart] {
                    // all but the titles, where text is written as text, escaped
                    let drawing: String = svg.split("<title>").map(|part| part.split_once("</title>").map_or(part, |t| t.1)).collect();
                    assert!(!svg.contains("<script") && !drawing.contains("1e999") && !drawing.contains("NaN") && !svg.chars().any(char::is_control), "{key}: {svg}");
                }
            }
        }
        // its own devices, the chart's crest, honours and the mirror: what is no device and no picture draws
        // nothing, a device far past its caps draws no more than they let through, and a picture's reference
        // that was never found, as a stranger's link brings it, is a gap
        let far = format!("M0,0 {}Z", "L1e999,5 LNaN,3 L9,1 L-7,4 ".repeat(400));
        let refs = ["picture:0123456789abcdef", "picture%3A0123456789abcdef", "data:image/svg+xml;base64,PHN2Zz4=", "data:image/png;base64,\"/><script>", "data:text/html,<script>"];
        for key in ["emblem", "emblemname", "badge", "badgename", "crestown", "image", "pips", "pip", "mirror"] {
            for value in [bad, &bad.repeat(300), &far, "1e999", "NaN", "-1e999", "99"].into_iter().chain(refs) {
                let get = |k: &str| match k {
                    _ if k == key => value.to_string(),
                    "labels" | "legend" => "1".into(),
                    "crest" => "own".into(),
                    "icon" => "foot".into(),
                    "imageonly" => "1".into(),
                    _ => String::new(),
                };
                let svg = render(&get);
                let vb = check(&svg);
                assert!(vb[2] < 2000.0 && vb[3] < 1000.0, "{key}: {vb:?}");
                assert!(!svg.contains("<image") && svg.matches(" L").count() <= mark(&[("icon", "foot")]).matches(" L").count() + own::MAX_POINTS, "{key}: {svg:.300}");
                let (chart, ..) = chart(&[(0, &get as &dyn Fn(&str) -> String)]);
                for svg in [svg, chart] {
                    let drawing: String = svg.split("<title>").map(|part| part.split_once("</title>").map_or(part, |t| t.1)).collect();
                    assert!(!svg.contains("<script") && !drawing.contains("1e999") && !drawing.contains("NaN") && !drawing.contains("<image") && !svg.chars().any(char::is_control), "{key}: {svg:.300}");
                }
            }
        }
        // the names a unit gives its colours, its device and its badge reach the key only as outlines, capped as labels are,
        // and a name in other letters is drawn as the box; and the checks name the unit only as text, which the page escapes
        for name in [bad, &bad.repeat(300), "\u{1F525}\u{4e2d}\u{6587}"] {
            let get = |k: &str| match k {
                "legend" | "labels" => "1".into(),
                "fill" | "charge" => "custom".into(),
                "colour" | "chargecolour" => "#2a3f7e".into(),
                "emblem" | "badge" => BADGE.into(),
                "colourname" | "emblemname" | "badgename" | "name" => name.into(),
                _ => String::new(),
            };
            let (svg, size, _) = chart(&[(0, &get as &dyn Fn(&str) -> String)]);
            let drawing: String = svg.split("<title>").map(|part| part.split_once("</title>").map_or(part, |t| t.1)).collect();
            assert!(!svg.contains("<script") && !drawing.contains("1e999") && !drawing.contains("NaN") && !svg.chars().any(char::is_control), "{svg:.300}");
            assert!(size[0] < 4000.0, "names are capped: {size:?}");
            assert!(checks(&[(0, &get as &dyn Fn(&str) -> String)]).len() == 1);
        }
        // a unit wears a colour of its own only while its choice is made: the wells always send one
        let worn_by = |pairs: &[(&str, &str)]| worn(&|k| pairs.iter().find(|p| p.0 == k).map_or(String::new(), |p| p.1.into()));
        let wells = [("colour", "#C9A227"), ("colour2", "#123456"), ("chargecolour", "#ffffff")];
        assert!(worn_by(&wells).is_empty());
        assert_eq!(worn_by(&[&wells[..], &[("fill", "custom"), ("livery", "bend"), ("charge", "custom")]].concat()), ["#c9a227", "#123456", "#ffffff"]);
        assert!(worn_by(&[&[("livery", "\"><script>"), ("fill", "custom"), ("colour", bad)], &wells[..]].concat()).is_empty());
        // a picture is an image's data URL in base64, and nothing else passes for one
        assert!(picture("data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB").is_some());
        let long = format!("data:image/png;base64,{}", "A".repeat(MAX_PICTURE));
        for bad in ["data:image/svg+xml;base64,PHN2Zz4=", "data:image/png;base64,\"/><script>", "https://example.com/a.png", "data:image/png;base64,", "data:image/png;base64,QUJD===", "data:image/png,iVBOR", &long] {
            assert!(picture(bad).is_none(), "{bad:.60}");
        }
    }

    /// What a link puts in a colour or a name can't end the attribute it is written in, however short it is.
    #[test]
    fn attributes_can_not_be_ended() {
        assert_eq!(["#12aBcF", "#\"><b>", "#12345", "#12345g", "#1234567", "1234567"].map(hex), [Some("#12aBcF"), None, None, None, None, None]);
        assert_eq!(esc("a\"b<c>d&e\u{1}\u{fffe}"), "a&quot;b&lt;c&gt;d&amp;e");
    }

    /// A chart of 15 units over 3 levels, in looks that stretch their marks every way. No mark comes
    /// nearer another than the chart's own spacing, every unit hangs below the one it is under, which
    /// stands midway over its own, and the lines between them turn in clear ground.
    #[test]
    fn chart_keeps_its_marks_apart() {
        // which unit each is under, and its look
        let tree: [(Option<usize>, &str); 15] = [
            (None, "folk=dwarf&icon=lord&size=army&command=1&labels=1&name=Throng of the Eastern Gate&commander=Thane Borri&count=1,250&scale=50"),
            (Some(0), "icon=foot&size=regiment&stack=3&labels=1&name=Ironguard&throng=3rd Throng"),
            (Some(1), "icon=foot&size=company"),
            (Some(1), "icon=foot&size=company&status=destroyed"),
            (Some(1), "icon=spears&size=company&adjust=reinforced&fill=none"),
            (Some(0), "folk=manling&icon=cavalry&size=regiment&direction=90&labels=1&name=Outriders of the Border Princes"),
            (Some(5), "folk=manling&icon=cavalry&size=troop&direction=200&command=1"),
            (Some(0), "icon=crossbows&size=cohort&warband=1&feint=1&labels=1&count=600&sighted=Dawn&location=East gate&wargear=Great axes&notes=Oath-sworn"),
            (Some(7), "folk=elf&icon=bows&size=company&standing=neutral&fill=none"),
            (Some(7), "folk=elf&icon=bows&size=file&standing=neutral&labels=1&name=Wardens"),
            (Some(7), "folk=other&icon=beasts&size=band&stack=4&command=1"),
            (Some(7), "folk=goblin&icon=foot&standing=foe&status=expected"),
            (Some(0), "folk=orc&icon=brutes&standing=foe&labels=1&sighted=Three nights past, by the ford&throng=Sworn to no host that we know of"),
            (Some(0), "inscription=IRON&size=company"),
            (Some(13), "icon=monster&size=lone&labels=1&name=The Anvil"),
        ];
        let maps: Vec<HashMap<&str, &str>> = tree.iter().map(|u| u.1.split('&').filter_map(|p| p.split_once('=')).collect()).collect();
        let gets: Vec<_> = maps.iter().map(|m| move |k: &str| m.get(k).copied().unwrap_or("").to_string()).collect();
        let mut units: Vec<Unit> = vec![];
        for (i, (up, _)) in tree.iter().enumerate() {
            units.push((up.map_or(0, |p| units[p].0 + 1), &gets[i]));
        }
        let n = units.len();
        let (svg, size, boxes) = chart(&units);

        // the picture: as large as its marks need and as the top unit's export size asks, every mark in it as drawn alone
        let vb: Vec<f64> = svg.split("viewBox=\"").nth(1).unwrap().split('"').next().unwrap().split(' ').map(|v| v.parse().unwrap()).collect();
        let head = &svg[..svg.find("<path").unwrap()];
        assert!(svg.starts_with("<svg ") && svg.ends_with("</g></svg>"), "{head}");
        assert_eq!((vb[2], vb[3], boxes.len()), (round(size[0]), round(size[1]), n));
        assert!(head.contains(&format!(" width=\"{}\" height=\"{}\" ", (size[0] / 2.0).round(), (size[1] / 2.0).round())), "{head}");
        assert!(head.ends_with("<title>Dwarf, Lord / General, XX Army / Throng, Throng of the Eastern Gate: order of battle, 26 units</title>"), "{head}");
        let spots = stand_clear(&units, &svg, &boxes);
        assert_eq!(spots.len(), n);
        for (i, unit) in units.iter().enumerate() {
            let alone = render(unit.1);
            let (own, at, b) = (check(&alone), spots[i], boxes[i]);
            assert!(svg.contains(&format!("\">{}</g>", &alone[alone.find('>').unwrap() + 1..alone.len() - 6])), "unit {i} is not drawn as it is alone");
            let moved = [at.0 + own[0] - vb[0], at.1 + own[1] - vb[1], own[2], own[3]];
            assert!((0..4).all(|k| (b[k] - moved[k]).abs() < 0.02), "unit {i} has the box {b:?}, its mark lies at {moved:?}");
            assert!(b[0] > -0.01 && b[1] > -0.01 && b[0] + b[2] < size[0] + 0.01 && b[1] + b[3] < size[1] + 0.01, "unit {i} is cut off: {b:?} in {size:?}");
        }

        // the first path holds the lines, one for each unit that is under another
        let all = paths(&svg);
        assert!(all.iter().all(|p| p.1.iter().all(|s| s.0.iter().all(|q| q.0.is_finite() && q.1.is_finite()))), "a number that is none");
        let lines = &all[0].1;
        assert_eq!(lines.len(), n - 1);
        // in an ink of their own, which no mark has: the stem of unit 5's arrow lies right along the line down to unit 6, and must show
        let line = LOOKS[0].line;
        assert_eq!((svg.matches(line).count(), svg.find(line) < svg.find("<g ")), (1, true));
        // the units under 1 and under 7 are the lowest level under a unit that is not the top: each a stack
        let kids = |i: usize| (0..n).filter(|&j| tree[j].0 == Some(i)).collect::<Vec<usize>>();
        let stacked: Vec<bool> = (0..n).map(|i| i > 0 && kids(i).len() > 1 && kids(i).iter().all(|&j| kids(j).is_empty())).collect();
        assert_eq!(stacked.iter().filter(|s| **s).count(), 2);
        for (i, (up, _)) in tree.iter().enumerate() {
            let under = kids(i);
            if let (Some(&first), Some(&last)) = (under.first(), under.last()) {
                assert!((spots[first].0 + spots[last].0 - 2.0 * spots[i].0).abs() < 0.03, "unit {i} does not stand midway over its own");
                let ordered = |w: &[usize]| if stacked[i] { spots[w[0]].0 == spots[w[1]].0 && spots[w[0]].1 < spots[w[1]].1 } else { spots[w[0]].0 < spots[w[1]].0 };
                assert!(under.windows(2).all(ordered), "the units under {i} are out of order");
            }
            let Some(p) = *up else { continue };
            let (top, foot) = (boxes[i][1] + vb[1], boxes[p][1] + boxes[p][3] + vb[1]);
            assert!(top > foot + DROP - 0.01, "unit {i} does not hang below unit {p}");
            // its line: down from the foot of the frame above, across in the clear ground between the rows, and down to just short of its own
            // top; in a stack, all but the first go across to the stack's line, down it, and across in the clear ground above their own mark
            let line = &lines[i - 1].0;
            let (turn, from, to) = (line[1].1, spots[i].0 + 100.0, spots[p].0 + 100.0);
            let mut runs = vec![(to, line[0].1), (to, turn), (from, turn), (from, top - 5.0)];
            if stacked[p] && i - 1 != p {
                runs.splice(2..3, [(line[2].0, turn), (line[2].0, top - DROP / 2.0), (from, top - DROP / 2.0)]);
            }
            assert!(line.len() == runs.len() && line.iter().zip(&runs).all(|(a, b)| (a.0 - b.0).abs() < 0.02 && (a.1 - b.1).abs() < 0.02), "the line of unit {i} runs {line:?}, not {runs:?}");
            assert!(turn < top - 20.0 && turn > foot + 20.0, "the line of unit {i} turns at {turn}, between {foot} and {top}");
            assert!(line.iter().all(|q| q.0 > vb[0] && q.0 < vb[0] + vb[2]), "the line of unit {i} runs out of the picture");
            let frame = FRAMES.iter().find(|f| f.id == maps[p].get("folk").copied().unwrap_or("dwarf")).unwrap();
            let end = line[0].1 - spots[p].1;
            assert!(inside(&points(frame.d), (100.0, end - 1.0)) && !inside(&points(frame.d), (100.0, end + 1.0)), "the line of unit {i} does not end at the foot of the frame above");
        }
    }

    /// A look passes from one unit to another, and nothing else of it does.
    #[test]
    fn looks_are_worn() {
        let (a, b) = ("folk=elf&fill=custom&name=A%26B&colour=%23ff0000&fillet=1", "fill=dark&folk=orc&colour=%2300ff00");
        assert_eq!(wear("", a), "fill=custom&colour=%23ff0000");
        assert_eq!(wear(b, a), "folk=orc&fill=custom&colour=%23ff0000");
        assert_eq!(wear(a, ""), "folk=elf&name=A%26B&fillet=1");
        assert_eq!(wear(&wear(a, ""), &wear("", a)), wear(a, a));
    }

    /// A template has so many units of each level under each unit of the level above, and never more than a chart holds.
    #[test]
    fn a_template_is_filled_level_by_level() {
        let starts = |mode: &str, top: &str| levels(mode, top).iter().map(|l| (l.0, l.2)).collect::<Vec<_>>();
        assert_eq!(starts("40k", "battalion"), [("company", 3), ("platoon", 3), ("section", 0), ("squad", 0), ("team", 0)]);
        assert_eq!(starts("40k", "platoon"), [("section", 0), ("squad", 3), ("team", 3)]);
        assert_eq!(starts("", "battle"), [("cohort", 0), ("regiment", 3), ("company", 3), ("troop", 0), ("file", 0), ("band", 0), ("lone", 0)]);
        assert_eq!(starts("", "file"), [("band", 3), ("lone", 0)]);
        // every echelon of both modes has one that a chart can hold
        for mode in ["", "40k"] {
            for size in kit(mode).sizes {
                let counts: Vec<usize> = std::iter::once(1).chain(levels(mode, size.0).iter().map(|l| l.2)).collect();
                assert!(template(&counts).is_some_and(|units| units[0] == (0, 0) && units.len() <= 13), "{mode:?} {}", size.0);
            }
        }
        // each unit is told as its depth and its level, and a level of none is left out
        let said = |counts: &[usize]| template(counts).unwrap().iter().map(|u| format!("{}{}", u.0, u.1)).collect::<String>();
        assert_eq!([said(&[1]), said(&[1, 2, 3]), said(&[1, 0, 2, 0])], ["00", "001122222211222222", "001212"]);
        let many = |counts: &[usize]| template(counts).map(|units| units.len());
        assert_eq!([many(&[1, MAX_UNITS - 1]), many(&[1, MAX_UNITS]), many(&[1, 22, 22]), many(&[1, usize::MAX / 2 + 1, 1])], [Some(MAX_UNITS), None, None, None]);
    }

    /// A chart is built a step at a time, and a link keeps it whole.
    #[test]
    fn chart_is_built_and_kept() {
        let said = |units: &[(usize, char)]| units.iter().map(|u| format!("{}{}", u.0, u.1)).collect::<String>();
        let mut units = vec![(0, 'a')];
        // a new unit goes last under the one it is added to, as a copy of it, and is the one to edit next
        for (to, name) in [(0, 'b'), (0, 'c'), (1, 'd')] {
            let new = edit(&mut units, to, "add");
            assert_eq!(units[new], (units[to].0 + 1, units[to].1));
            units[new].1 = name;
        }
        assert_eq!(said(&units), "0a1b2d1c");
        // a sibling goes beside its unit, after all that is under it, as a copy of the unit alone; a top unit's is one more
        let mut more = units.clone();
        assert_eq!((edit(&mut more, 1, "sibling"), said(&more).as_str()), (3, "0a1b2d1b1c"));
        assert_eq!((edit(&mut more, 2, "sibling"), edit(&mut more, 0, "sibling"), said(&more).as_str()), (3, 6, "0a1b2d2d1b1c0a"));
        // a twin is a copy of the unit and all under it, beside it
        let mut twins = units.clone();
        assert_eq!((edit(&mut twins, 1, "twin"), said(&twins).as_str()), (3, "0a1b2d1b2d1c"));
        assert_eq!((edit(&mut twins, 5, "twin"), edit(&mut twins, 0, "twin"), said(&twins).as_str()), (6, 7, "0a1b2d1b2d1c1c0a1b2d1b2d1c1c"));
        // all top units but the last may go, the next to edit being the first
        let mut tops = vec![(0, 'a'), (1, 'b'), (0, 'c'), (1, 'd')];
        assert_eq!((edit(&mut tops, 0, "cut"), said(&tops).as_str(), edit(&mut tops, 0, "cut"), tops.len()), (0, "0c1d", 0, 2));
        // a unit changes places only with one under the same unit, a top unit with another, and an individual with another
        let hero = "relation=embedded";
        let tree = [(0, ""), (1, ""), (2, ""), (1, hero), (1, ""), (1, hero), (2, ""), (1, hero), (0, ""), (0, hero)];
        let beside = |left: bool| list("", &tree, |units| (0..units.len()).map(|i| neighbour(units, i, left, |j| embedded(units, j))).collect::<Vec<_>>());
        assert_eq!(beside(true), [None, None, None, None, Some(1), Some(4), None, Some(3), Some(0), Some(8)]);
        assert_eq!(beside(false), [Some(8), Some(4), None, Some(7), Some(5), None, None, None, Some(9), None]);
        // a unit is cut with all that is under it, leaving the unit above to edit; the last top unit stays
        assert_eq!((edit(&mut units, 1, "cut"), said(&units).as_str()), (0, "0a1c"));
        assert_eq!((edit(&mut units, 0, "cut"), edit(&mut units, 1, "polish"), said(&units).as_str()), (0, 1, "0a1c"));
        // a unit goes last under another with all that is under it, up or down the chart, and none goes under itself or a
        // unit under it
        let mut units = vec![(0, 'a'), (1, 'b'), (2, 'c'), (3, 'd'), (1, 'e'), (2, 'f')];
        assert_eq!((assign(&mut units, 2, Spot::Under(4)), said(&units).as_str()), (4, "0a1b1e2f2c3d"));
        assert_eq!((assign(&mut units, 4, Spot::Under(1)), said(&units).as_str()), (2, "0a1b2c3d1e2f"));
        assert_eq!((assign(&mut units, 3, Spot::Under(0)), said(&units).as_str()), (5, "0a1b2c1e2f1d"));
        assert_eq!((assign(&mut units, 0, Spot::Under(2)), assign(&mut units, 1, Spot::Under(2)), assign(&mut units, 1, Spot::Under(1)), said(&units).as_str()), (0, 1, 1, "0a1b2c1e2f1d"));
        // or beside another, at its depth, before it or after all that is under it, never beside itself or a unit under it
        assert_eq!((assign(&mut units, 5, Spot::Before(1)), said(&units).as_str()), (1, "0a1d1b2c1e2f"));
        assert_eq!((assign(&mut units, 1, Spot::After(2)), said(&units).as_str()), (3, "0a1b2c1d1e2f"));
        assert_eq!((assign(&mut units, 4, Spot::Before(2)), said(&units).as_str()), (2, "0a1b2e3f2c1d"));
        assert_eq!((assign(&mut units, 1, Spot::After(1)), assign(&mut units, 1, Spot::Before(4)), said(&units).as_str()), (1, 1, "0a1b2e3f2c1d"));
        // or out to the top, where it is a command of its own; and beside a top unit it is one too, first of all if it goes there
        assert_eq!((assign(&mut units, 2, Spot::Top), said(&units).as_str()), (4, "0a1b2c1d0e1f"));
        assert_eq!((assign(&mut units, 1, Spot::Before(0)), said(&units).as_str()), (0, "0b1c0a1d0e1f"));
        assert_eq!((assign(&mut units, 0, Spot::Under(2)), said(&units).as_str()), (2, "0a1d1b2c0e1f"));
        assert_eq!((assign(&mut units, 0, Spot::Top), said(&units).as_str()), (2, "0e1f0a1d1b2c"));

        let kept = vec![(0, "folk=elf&name=A%26B".to_string()), (1, "folk=orc".to_string()), (2, String::new()), (1, "folk=orc&labels=1".to_string())];
        assert_eq!(to_link(&kept), "folk=elf&name=A%26B&sub=1&folk=orc&sub=2&&sub=1&folk=orc&labels=1");
        assert_eq!(from_link(&to_link(&kept)), kept);
        // a link to a single mark, as the page has always written them, is a chart of one and stays as it was
        let single = "folk=elf&icon=foot&name=&labels=1&scale=100";
        assert_eq!((from_link(single), to_link(&from_link(single)).as_str()), (vec![(0, single.to_string())], single));
        assert_eq!(from_link(""), [(0, String::new())]);
        // a link from before relations ticked a box for an attached unit
        assert_eq!(from_link("a=1&sub=1&attached=1&b=2"), [(0, "a=1".to_string()), (1, "relation=attached&b=2".to_string())]);
        // the address keeps a link packed, a chart's in a fraction of its length, and reads a link from before as it stands
        let chart = format!("mode=&style=ledger&{single}{}", "&sub=1&folk=dwarf&icon=foot&name=Ironguard&labels=1&scale=100".repeat(20));
        assert!(pack(&chart).len() < chart.len() / 4);
        for link in ["", "a", "ab", "abc", single, &chart] {
            assert_eq!(unpack(&pack(link)), link);
        }
        assert_eq!(unpack(&chart), chart);
        // a link pasted with a character after it, as at the end of a sentence, still opens
        for after in [".", ")", ",", " "] {
            assert_eq!(unpack(&(pack(&chart) + after)), chart);
        }
        // a packed link that is broken, or that unpacks to more than any chart, is no chart
        assert_eq!([unpack("chart=AB!"), unpack("chart=AAAA"), unpack(&pack(&"a".repeat(MAX_UNPACKED + 1)))], [""; 3]);
        // every label of the largest chart, full of letters that a link writes in nine, with as much again for the other fields
        assert!(MAX_UNITS * LABELS.len() * MAX_LABEL * "%E4%BD%A0".len() * 3 / 2 < MAX_UNPACKED);
        // the address leaves out what is as the forms start, so that a chart with nothing set yet is told in a few words,
        // and nothing else: a box or a size that was cleared is written so
        let fresh = "mode=40k&style=munitorum&title=&legend=1&folk=guard&icon=&standing=friend&stack=1&status=present&name=&labels=1&fill=light&colour=%23c9a227&pip=star&scale=100";
        assert_eq!(lean(fresh), "mode=40k&legend=1&folk=guard&labels=1");
        let set = "legend=&folk=elf&standing=foe&name=100&labels=&scale=&sub=1&folk=dwarf&sub=2&folk=orc&stack=10&labels=1";
        assert_eq!((lean(set).as_str(), lean(&format!("mode=&{set}&rim=")).as_str()), (set, set));
        // depths that make no tree are pulled into one
        let depths: Vec<usize> = from_link("a=1&sub=7&b=2&sub=0&c=3&sub=x&sub=3&d=4").iter().map(|u| u.0).collect();
        assert_eq!(depths, [0, 1, 0, 1, 2]);
        // a link cannot fill a chart past what it holds, and nor can the button
        let mut full = from_link(&"&sub=1".repeat(MAX_UNITS * 3));
        assert_eq!((full.len(), edit(&mut full, 7, "add"), edit(&mut full, 7, "sibling"), full.len()), (MAX_UNITS, 7, 7, MAX_UNITS));
        assert_eq!((edit(&mut full, 7, "cut"), edit(&mut full, 3, "add"), full.len()), (0, 4, MAX_UNITS));
        assert_eq!((edit(&mut full, 7, "cut"), edit(&mut full, 3, "sibling"), full.len()), (0, 5, MAX_UNITS));
        // a twin that would not fit whole is not made at all
        let mut nearly = vec![(1, ()); MAX_UNITS];
        (nearly[0].0, nearly[MAX_UNITS - 1].0) = (0, 2);
        assert_eq!((edit(&mut nearly, MAX_UNITS - 2, "twin"), nearly.len()), (MAX_UNITS - 2, MAX_UNITS));
        nearly.truncate(MAX_UNITS - 1);
        assert_eq!((edit(&mut nearly, MAX_UNITS - 2, "twin"), nearly.len()), (MAX_UNITS - 1, MAX_UNITS));
    }

    /// A chart of `tree` (each unit's depth and fields), every unit with the chart-wide fields `look` as well.
    fn grim_chart(look: &str, tree: &[(usize, &str)]) -> (String, [f64; 2], Vec<[f64; 4]>, String) {
        let maps: Vec<HashMap<&str, &str>> = tree.iter().map(|u| look.split('&').chain(u.1.split('&')).filter_map(|p| p.split_once('=')).collect()).collect();
        let gets: Vec<_> = maps.iter().map(|m| move |k: &str| m.get(k).copied().unwrap_or("").to_string()).collect();
        let units: Vec<Unit> = tree.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
        let (svg, size, boxes) = chart(&units);
        let dressed = dress(&svg, units[0].1);
        (svg, size, boxes, dressed)
    }

    const ARMY: [(usize, &str); 7] = [
        (0, "folk=guard&icon=aquila&size=army&command=1&labels=1&name=4621st Army&commander=Lord General Varnus"),
        (1, "folk=guard&icon=infantry&size=regiment&labels=1&name=Tallarn 22nd"),
        (2, "folk=guard&icon=infantry&size=company&mod2=veteran"),
        (2, "folk=mechanicus&icon=enginseer&size=squad&relation=attached"),
        (1, "folk=guard&icon=armour&size=regiment&labels=1&name=Tallarn 3rd Armoured"),
        (2, "folk=guard&icon=armour&size=company&status=bloodied"),
        (1, "folk=xenos&icon=infantry&standing=hostile&size=division&status=expected"),
    ];

    /// The same for the fantasy mode, with a mark of every standing.
    const THRONG: [(usize, &str); 8] = [
        (0, "folk=dwarf&icon=lord&size=army&command=1&labels=1&name=Throng of Duragrim&commander=High Thane Brokk&fill=custom&colour=#c9a227"),
        (1, "folk=dwarf&icon=foot&size=regiment&stack=2&labels=1&name=Hearthguard"),
        (2, "folk=dwarf&icon=foot&size=company&mod2=veteran&fill=medium"),
        (2, "folk=dwarf&icon=smith&size=lone&relation=attached"),
        (1, "folk=manling&icon=cavalry&size=regiment&labels=1&name=Westmark Lances&fill=dark"),
        (2, "folk=elf&icon=bows&size=company&standing=neutral&status=bloodied&fill=none"),
        (2, "folk=goblin&icon=beasts&size=band&standing=unknown"),
        (1, "folk=orc&icon=brutes&standing=foe&size=battle&status=expected"),
    ];

    /// A 40k chart wears its look: its trappings lie clear of every mark and inside the picture, a unit
    /// attached to another hangs from a dashed line, and the saved picture lies on the look's paper.
    #[test]
    fn grim_chart_wears_its_look() {
        let bare = "mode=40k&style=munitorum&lines=barbed&crest=none&border=none&seal=none";
        let full = "mode=40k&style=munitorum&lines=barbed&crest=aquila&border=gothic&seal=wax&title=Taros&marking=Vermillion&footer=Only in death does duty end";
        let (plain, ..) = grim_chart(bare, &ARMY);
        let (svg, size, boxes, dressed) = grim_chart(full, &ARMY);
        let vb = viewbox(&svg);
        assert_eq!((vb[2], vb[3], boxes.len()), (round(size[0]), round(size[1]), ARMY.len()));
        assert!(svg.starts_with("<svg ") && svg.ends_with("</g></svg>") && !svg.contains("NaN") && !svg.contains("inf"));
        assert!(boxes.iter().all(|b| b[0] > -0.01 && b[1] > -0.01 && b[0] + b[2] < size[0] + 0.01 && b[1] + b[3] < size[1] + 0.01), "{boxes:?}");
        // the trappings are what the chart has that the bare one has not: the marks and the lines stand where they stood
        let bare = paths(&plain);
        let trappings: Vec<_> = paths(&svg).into_iter().filter(|p| !bare.contains(p)).collect();
        assert!(trappings.len() >= 8, "title, crest, two markings, motto, two rules, studs and seal: {}", trappings.len());
        let marks: Vec<[f64; 4]> = boxes.iter().map(|b| [b[0] + vb[0], b[1] + vb[1], b[0] + b[2] + vb[0], b[1] + b[3] + vb[1]]).collect();
        for (_, subs) in &trappings {
            for &(x, y) in subs.iter().flat_map(|s| &s.0) {
                assert!(x > vb[0] && y > vb[1] && x < vb[0] + vb[2] && y < vb[1] + vb[3], "({x}, {y}) is outside the picture {vb:?}");
                assert!(!marks.iter().any(|m| x > m[0] && x < m[2] && y > m[1] && y < m[3]), "({x}, {y}) lies on a mark");
            }
        }
        // the one attached unit: barbed wire to the others, a dashed line to it, drawn first: the wire lies over it on a
        // strip of the paper where both run down from the Tallarn 22nd
        assert_eq!((svg.matches("stroke-dasharray=\"14 8\"").count(), svg.matches("#8e1b17").count()), (1, 1));
        let pos = |s: &str| svg.find(s).unwrap();
        assert!(pos("stroke-dasharray=\"14 8\"") < pos("stroke=\"#eadcb6\" stroke-width=\"6\"") && pos("stroke=\"#eadcb6\" stroke-width=\"6\"") < pos("<g "));
        // saved, it lies on its paper, which covers the whole picture and a little more
        let at = dressed.find("</title>").unwrap() + 8;
        let ground = &paths(&dressed[at..])[0];
        assert!(ground.0.contains("#eadcb6") && dressed.replacen(&dressed[at..dressed[at..].find("/>").unwrap() + at + 2], "", 1) == svg);
        let corners = &ground.1[0].0;
        assert_eq!((corners[0], corners[2]), ((round(vb[0] - 10.0), round(vb[1] - 10.0)), (round(vb[0] + vb[2] + 10.0), round(vb[1] + vb[3] + 10.0))));
        // a fantasy chart lies on the paper of a look of its own mode, and every crest of either mode is drawn
        assert!(dress(&svg, &|_| String::new()).contains(&format!("Z\" fill=\"{}\"/>", LOOKS[0].paper)));
        for (mode, tree) in [("40k", &ARMY[..]), ("", &THRONG[..])] {
            // your own crest is the look's own device
            let drawn = |crest: &str| paths(&grim_chart(&format!("mode={mode}&crest={crest}&crestown=M0,0 L10,0 L10,10 Z"), tree).0).len();
            for (crest, _) in choices(mode).into_iter().find(|c| c.0 == "crest").unwrap().1.into_iter().skip(1) {
                assert!(drawn(crest) > drawn("none"), "{mode:?} draws no {crest}");
            }
        }
    }


    /// The fast writer of numbers writes what the plain one does, whatever the number.
    #[test]
    fn numbers_are_written_as_they_are_rounded() {
        let odd = [0.0, -0.0, 0.004, -0.004, 0.005, -0.005, 99.995, -99.995, 0.1, 0.05, -7.5, 1e12, 9_999_999_999_999.99, 1e13, 1e14, 1e16, f64::MAX, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
        let mut throw = dice(5);
        // of every size up to a thousand million, and either sign
        let many: Vec<f64> = (0..300_000).map(|i| (throw(1 << 30) as f64 - (1 << 29) as f64) / 10f64.powi(i % 9)).collect();
        for v in odd.into_iter().chain(many) {
            let mut out = String::new();
            num(&mut out, v);
            assert_eq!(out, format!("{}", round(v)), "{v:?}");
        }
    }

    /// A chain of formations, each the next one's and each with twenty kinds of equipment of its own, keeps
    /// to the limit on kinds: its key lists no more in a row, and no total that the limit cut short is checked.
    /// The rows of a long chain share a limit between them, for the HQ elements as for the totals.
    #[test]
    fn kinds_keep_to_their_limit() {
        let tree: Vec<String> = (0..200).map(|i| format!("folk=guard&icon=armour&name=F{i}&hqkit={}", (0..20).map(|k| format!("1 k{i}x{k}")).collect::<Vec<_>>().join(","))).collect();
        let mut maps: Vec<HashMap<&str, &str>> = tree.iter().map(|u| "mode=40k&style=app6&legend=1".split('&').chain(u.split('&')).filter_map(|p| p.split_once('=')).collect()).collect();
        // the top states one kind that it holds, wrongly, and one that its full list had no room for
        maps[0].insert("wargear", "2 k0x0,1 k49x0");
        let gets: Vec<_> = maps.iter().map(|m| move |k: &str| m.get(k).copied().unwrap_or("").to_string()).collect();
        let units: Vec<Unit> = gets.iter().enumerate().map(|(i, get)| (i, get as _)).collect();
        assert_eq!(tallies(&units)[0].kit.len(), MAX_KINDS + 1);
        // 17 MB with 40 kinds in every row, and 9 MB with them for the HQ elements alone
        let long = chart(&units).0.len();
        assert!(long < 7_000_000, "{long}");
        let units = &units[..50];
        assert_eq!(checks(units), [("F0: equipment lists 2 k0x0, but the HQ element and subordinate units total 1.".to_string(), Some(0))]);
        let (svg, ..) = chart(units);
        // more than 15 MB without the limit
        assert!(svg.len() < 4_000_000, "{}", svg.len());
    }

    /// A formation with no strength of its own shows all held under its command: its HQ's own, its units',
    /// and an attached unit's, but not a detached unit's, one's in support or a foe's. A stated figure that
    /// differs is listed, and so are units alike that wear different marks. Each relation has its own line.
    #[test]
    fn strength_adds_up_and_is_checked() {
        let look = "mode=40k&style=app6";
        let tree: [(usize, &str); 11] = [
            (0, "folk=guard&icon=armour&size=battalion&labels=1&name=1st Bn&hqcount=5&hqkit=1 Leman Russ"),
            (1, "folk=guard&icon=armour&size=company&labels=1&name=A Coy&count=20&wargear=4 Leman Russ&hqcount=5&hqkit=1 Leman Russ"),
            (2, "folk=guard&icon=armour&size=platoon&labels=1&name=1 Sqn&count=15&wargear=3 Leman Russ&mod2=tracked"),
            (1, "folk=guard&icon=armour&size=company&labels=1&name=B Coy&count=21&hqcount=5&hqkit=1 Leman Russ"),
            (2, "folk=guard&icon=armour&size=platoon&labels=1&name=2 Sqn&count=15&wargear=3 Leman Russ&mod2=wheeled"),
            (1, "folk=mechanicus&icon=enginseer&size=squad&labels=1&name=Enginseers&count=6&wargear=2 Servitors&relation=attached"),
            (1, "folk=guard&icon=recon&size=platoon&labels=1&name=Recce&count=12&relation=detached"),
            (1, "folk=guard&icon=artillery&size=company&labels=1&name=Battery&count=30&relation=support"),
            (1, "folk=guard&icon=infantry&size=company&standing=hostile&labels=1&name=Foe&count=100"),
            (1, "folk=guard&icon=infantry&size=squad&labels=1&name=Lost"),
            // an individual, whom the battalion's strength counts already
            (1, "folk=guard&icon=armour&relation=embedded&labels=1&name=Sgt Kell&count=1&wargear=3 Leman Russ"),
        ];
        let maps: Vec<HashMap<&str, &str>> = tree.iter().map(|u| look.split('&').chain(u.1.split('&')).filter_map(|p| p.split_once('=')).collect()).collect();
        let gets: Vec<_> = maps.iter().map(|m| move |k: &str| m.get(k).copied().unwrap_or("").to_string()).collect();
        let units: Vec<Unit> = tree.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
        let t = tallies(&units);
        // 5 at the battalion's HQ, 20 in each company, whatever B Coy states, and 6 attached; Lost gave no count
        assert_eq!((t[0].pers, t[0].pers()), (51, "51+".to_string()));
        assert_eq!(listed(&t[0].kit, MAX_KINDS), "9 Leman Russ, 2 Servitors");
        assert_eq!((t[3].pers, listed(&t[3].kit, MAX_KINDS)), (20, "4 Leman Russ".to_string()));
        assert_eq!(checks(&units), [
            ("B Coy: strength is 21, but the HQ element and subordinate units total 20.".to_string(), Some(3)),
            ("1 Sqn and 2 Sqn have the same unit type and equipment but different modifiers.".to_string(), None),
        ]);
        // the fantasy mode uses the same wording
        let throng = keyed("", &[(0, "folk=dwarf&icon=lord&size=army&labels=1&name=Throng&count=7&wargear=4 war engines"), (1, "folk=dwarf&icon=foot&count=40&wargear=3 war engines")]).1;
        assert_eq!(throng, [
            "Throng: strength is 7, but the HQ element and subordinate units total 40; equipment lists 4 war engines, but the HQ element and subordinate units total 3.",
        ]);
        // drawn with its strength added up, and reinforced by the Enginseers and reduced by the Recce
        let (svg, ..) = chart(&units);
        let alone = render(&|k: &str| match k {
            "count" => "51+".to_string(),
            "adjust" => "both".to_string(),
            _ => gets[0](k),
        });
        assert!(svg.contains(&alone[alone.find('>').unwrap() + 1..alone.len() - 6]), "the battalion is not drawn with its strength and (+-)");
        // a unit that commands none holds the strength and the equipment it states, whatever its HQ fields say, and what those
        // say only where it states nothing; a strength in words is not known, though its HQ personnel are a number: both are meant
        let coy = |fields: &str| list(look, &[(0, "name=1st Bn"), (1, fields), (1, "name=B Coy&count=120&wargear=3 Leman Russ")], |units| {
            let t = tallies(units);
            assert!(checks(units).is_empty());
            (t[0].pers(), listed(&t[0].kit, MAX_KINDS))
        });
        for (fields, pers, kit) in [
            ("count=120&hqcount=10&wargear=3 Leman Russ&hqkit=1 Chimera", "240", "6 Leman Russ"),
            ("hqcount=10&wargear=3 Leman Russ&hqkit=1 Chimera", "130", "6 Leman Russ"),
            ("count=4 tanks&hqcount=10", "120+", "3 Leman Russ"),
            ("hqcount=10&hqkit=1 Chimera", "130", "1 Chimera, 3 Leman Russ"),
        ] {
            assert_eq!(coy(fields), (pers.to_string(), kit.to_string()), "{fields}");
        }
        // a unit is reinforced by one attached to it and reduced by one detached from it, and one in support is neither
        let adjust = |subs: &[(usize, &str)]| list(look, &[&[(0, "name=Bn")], subs].concat(), |units| shown(units, &tallies(units), 0).1);
        assert_eq!(["support", "detached", "attached"].map(|r| adjust(&[(1, &format!("name=Coy&relation={r}"))])), ["", "reduced", "reinforced"]);
        assert_eq!(adjust(&[(1, "relation=support"), (1, "relation=detached"), (1, "relation=attached")]), "both");
        // solid lines to its own, dashed to the attached, dotted to the one in support, chain to the detached
        for dashes in ["14 8", "0.01 10", "16 5 3 5"] {
            assert_eq!(svg.matches(&format!("stroke-dasharray=\"{dashes}\"")).count(), 1, "{dashes}");
        }
        // an individual needs a unit to be in, and no units under it: else it is a unit, counted as one, and is listed
        let misplaced = keyed(look, &[(0, "name=A&relation=embedded"), (1, "name=B&relation=embedded"), (2, "name=C&count=9"), (2, "name=D&relation=embedded&count=1")]).1;
        assert_eq!(misplaced, ["A", "B"].map(|name| format!("{name}: an embedded individual needs a parent unit and can't have subordinates. It is drawn as a unit.")));
        // the figures a field may hold: a count, an estimate, at least so many; words are no count
        assert_eq!([count_of("1,250"), count_of("40?"), count_of("8+"), count_of("4 tanks"), count_of("")], [Some((1250, None)), Some((40, Some('?'))), Some((8, Some('+'))), None, None]);
        assert_eq!(listed(&kit_of("1 Rogal Dorn, Plasma pistol, 3 Rogal Dorns, 2 Leman Russ, 3 Atlas"), MAX_KINDS), "4 Rogal Dorns, 2 Leman Russ, 3 Atlas");
        // a list names MAX_KINDS kinds at the most, and says that there were more
        let kinds = |n: usize| (0..n).map(|k| format!("1 k{k}")).collect::<Vec<_>>().join(",");
        assert!(!listed(&kit_of(&kinds(MAX_KINDS)), MAX_KINDS).contains("more"));
        assert!([MAX_KINDS + 1, 1000].iter().all(|&n| listed(&kit_of(&kinds(n)), n).ends_with("1 k39, and more")));
        assert_eq!(thousands(1234567), "1,234,567");
        // the patterns of the relations never meet the look's own
        for own in ["solid", "dashed", "dotted", "chain", "double", "barbed"] {
            let p = patterns(own);
            assert!((0..4).all(|a| (0..a).all(|b| p[a] != p[b])), "{own}: {p:?}");
        }
    }

    /// An organisational chart's marks leave out movement, locations and times, and a strength says what it counts.
    #[test]
    fn organisational_display_and_strength() {
        let busy = [("labels", "1"), ("name", "Ironguard"), ("direction", "90"), ("location", "Grid 38"), ("sighted", "0600")];
        assert_eq!(mark(&[&busy[..], &[("display", "org")]].concat()), mark(&[("labels", "1"), ("name", "Ironguard"), ("display", "org")]));
        assert!(mark(&busy) != mark(&[("labels", "1"), ("name", "Ironguard")]));
        for mode in ["40k", ""] {
            assert_eq!(mark(&[("mode", mode), ("labels", "1"), ("count", "1,075")]), mark(&[("mode", mode), ("labels", "1"), ("count", "1,075 PERS")]));
        }
        assert_eq!(["4 tanks", "531 PERS", "40+ pers"].map(strength), ["4 tanks", "531 PERS", "40+ PERS"]);
    }

    /// The words of a key's picture stay on one line where they fit, and else take two, as even as the
    /// spaces allow, however long: a row of the key has room for no more.
    /// A unit's own words: text in a slot where no mark is, an echelon written out in place of its marks,
    /// the motto and the deeds under the labels, its own lettering on its mark alone, its chart's names for
    /// the echelons, long labels on two lines when the chart asks, and the displays that show less.
    #[test]
    fn words_are_its_own() {
        let drawn = |svg: &str| paths(svg).len();
        let foot = [("icon", "foot")];
        // slot text where no mark is picked, in the charge's colour, and nothing where a mark is
        assert_eq!(drawn(&mark(&[&foot[..], &[("tag1", "IX"), ("tag2", "3")]].concat())), drawn(&mark(&foot)) + 2);
        assert_eq!(mark(&[("mod1", "shields"), ("tag1", "IX")]), mark(&[("mod1", "shields")]));
        let charged = mark(&[("tag2", "IX"), ("charge", "custom"), ("chargecolour", "#123456")]);
        assert!(paths(&charged).last().unwrap().0.contains("#123456"), "{charged}");
        // a slot's text keeps to the mark's box, 32 by 14, however long
        // and inside the frame, on every frame of both modes, in each lettering
        let mut frames: Vec<(&Frame, Vec<(&str, &str)>)> = FRAMES.iter().map(|f| (f, vec![("folk", f.id)])).collect();
        frames.extend(imperial::SERVICES.iter().map(|f| (f, vec![("mode", "40k"), ("folk", f.id)])));
        frames.extend(imperial::APP6.iter().zip(imperial::STANDINGS).map(|(f, s)| (f, vec![("mode", "40k"), ("style", "app6"), ("standing", s.0)])));
        for (f, look) in &frames {
            // the blackletter with letters that reach over and under the line, in the slot nearer the edge they reach for
            for (tag, hand, t) in [("tag1", "", "WWWW"), ("tag2", "", "MMMMMMMMMMMMMMMM"), ("tag1", "military", "I"), ("tag2", "stonecraft", "IX"), ("tag1", "grenze", "lid"), ("tag2", "grenze", "3rd Jg"), ("tag2", "norse", "IX")] {
                let svg = mark(&[&look[..], &[(tag, t), ("hand", hand)]].concat());
                let e = painted(&format!("<path d=\"{}", svg.rsplit("<path d=\"").next().unwrap()), 0);
                assert!(e[2] - e[0] < 34.0 && ((e[0] + e[2]) / 2.0 - 100.0).abs() < 1.0, "{} {tag} {t}: {e:?}", f.id);
                for p in [(e[0], e[1]), (e[2], e[1]), (e[0], e[3]), (e[2], e[3])] {
                    assert!(rings(f.d).iter().any(|r| inside(r, p)), "{} {tag} {t}: {e:?}", f.id);
                }
            }
        }
        // an echelon written out takes the place of its marks, and what stacks on them stacks on it
        assert_eq!(mark(&[("size", "army"), ("sizetext", "CLAN")]), mark(&[("sizetext", "CLAN")]));
        let over = |more: &[(&str, &str)]| check(&mark(&[&[("warband", "1"), ("feint", "1"), ("labels", "1"), ("count", "40")], more].concat()))[1];
        assert!(over(&[("sizetext", "CLAN")]) < over(&[]) - 5.0);
        let wide = check(&mark(&[("sizetext", &"W".repeat(300))]));
        assert!(wide[2] < check(&mark(&[]))[2] + 1.0, "no wider than the frame: {wide:?}");
        // the motto and the deeds stand under the right-hand labels, one row each, and only with the labels
        let words = [("labels", "1"), ("motto", "Stone remembers"), ("deeds", "Hollow Pass")];
        let rows: Vec<f64> = paths(&mark(&words)).iter().rev().take(2).map(|p| p.1.iter().flat_map(|s| &s.0).map(|q| q.1).sum::<f64>() / p.1.iter().map(|s| s.0.len()).sum::<usize>() as f64).collect();
        assert!(rows[0] - rows[1] > 20.0 && rows[0] - rows[1] < 36.0, "{rows:?}");
        assert_eq!(mark(&words[1..]), mark(&[]));
        // its own lettering, on its mark only: the chart's key and title keep the chart's
        let pen = |svg: &str| svg.contains("bevel");
        assert_eq!(mark(&[("labels", "1"), ("name", "Ironguard"), ("hand", "military")]), mark(&[("labels", "1"), ("name", "Ironguard"), ("lettering", "military")]));
        assert_eq!(mark(&[("labels", "1"), ("name", "Ironguard"), ("hand", "imperial")]), mark(&[("labels", "1"), ("name", "Ironguard")]));
        let (svg, ..) = grim_chart("legend=1&title=Duragrim&size=army&labels=1&name=Ironguard&hand=military&adjust=both", &[(0, "")]);
        let first = svg.find("<g transform").unwrap();
        let key = svg.rfind("<g transform").unwrap();
        assert!(!pen(&svg[..first]) && pen(&svg[first..key]) && !pen(&svg[key..]), "{svg}");
        // the chart's names for its echelons, read forgivingly, in the title and in the key
        let names = "Company = Clan, nonsense, =Hold, regiment=, Army=Great throng";
        let named = |size: &str| describe(&|k| match k { "size" => size.into(), "sizenames" => names.into(), _ => String::new() });
        assert_eq!([named("company"), named("regiment"), named("army")], ["Clan", "II Regiment", "Great throng"]);
        let tree = [(0, "size=army&sizenames=army=Great throng"), (1, "size=company&sizenames=army=Great throng"), (1, "size=regiment&sizetext=GRT&sizenames=army=Great throng")];
        let maps: Vec<HashMap<&str, &str>> = tree.iter().map(|u| u.1.split('&').filter_map(|p| p.split_once('=')).collect()).collect();
        let gets: Vec<_> = maps.iter().map(|m| move |k: &str| m.get(k).copied().unwrap_or("").to_string()).collect();
        let units: Vec<Unit> = tree.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
        let words: Vec<String> = legend(&units, &LOOKS[0]).0.into_iter().map(|i| i.3).collect();
        assert!(words.contains(&"Great throng".to_string()) && words.contains(&"Company".to_string()), "{words:?}");
        // long labels on two lines, narrower, when the chart asks; short ones stay as they are
        let long = [("labels", "1"), ("name", "Ironguard of the Eastern Gate")];
        assert_eq!(drawn(&mark(&[&long[..], &[("wrap", "1")]].concat())), drawn(&mark(&long)) + 1);
        assert!(check(&mark(&[&long[..], &[("wrap", "1")]].concat()))[2] < check(&mark(&long))[2] - 150.0);
        // and with it every label is written small, the motto and the deeds too, on one line where it fits and on
        // two where it does not, the two nearer together than one row is to the next
        let short = [("labels", "1"), ("name", "Ironguard")];
        assert_eq!(drawn(&mark(&[&short[..], &[("wrap", "1")]].concat())), drawn(&mark(&short)));
        assert!(check(&mark(&[&short[..], &[("wrap", "1")]].concat()))[2] < check(&mark(&short))[2] - 40.0);
        let all = [("labels", "1"), ("wrap", "1"), ("mode", "40k"), ("name", "Ironguard of the Eastern Gate"), ("notes", "Oath-sworn"), ("commander", "Thane Borri"), ("motto", "Stone remembers what the hills forget"), ("deeds", "Hollow Pass, the Black Ford, Karak Varn")];
        let svg = mark(&all);
        let boxes: Vec<[f64; 4]> = paths(&svg).iter().rev().take(8).map(|p| p.1.iter().flat_map(|s| &s.0).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |e, q| [e[0].min(q.0), e[1].min(q.1), e[2].max(q.0), e[3].max(q.1)])).collect();
        assert!(boxes.iter().all(|b| b[3] - b[1] < 12.5), "{boxes:?}");
        // the deeds, the motto and the name in two lines each, nearer within a label than to the next
        let gap = |a: &[f64; 4], b: &[f64; 4]| a[1] - b[3];
        assert!(gap(&boxes[0], &boxes[1]) < gap(&boxes[1], &boxes[2]) && gap(&boxes[2], &boxes[3]) < gap(&boxes[1], &boxes[2]), "{boxes:?}");
        assert!(mark(&[("labels", "1"), ("count", "40"), ("adjust", "both"), ("wrap", "1")]) == mark(&[("labels", "1"), ("count", "40"), ("adjust", "both")]));
        // the displays that show less: the names and strengths alone, or all but the notes
        let busy = [("labels", "1"), ("name", "Ironguard"), ("count", "40"), ("notes", "Oath-sworn"), ("commander", "Borri"), ("wargear", "Axes"), ("motto", "Stone remembers"), ("location", "East gate")];
        assert_eq!(mark(&[&busy[..], &[("display", "names")]].concat()), mark(&[("labels", "1"), ("name", "Ironguard"), ("count", "40")]));
        assert_eq!(mark(&[&busy[..], &[("display", "nonotes")]].concat()), mark(&busy.iter().copied().filter(|p| p.0 != "notes").collect::<Vec<_>>()));
    }

    #[test]
    fn key_words_take_two_lines_at_most() {
        let w = |t: &str| t.len() as f64;
        assert_eq!(halve("Battalion", &w, 10.0), ["Battalion"]);
        assert_eq!(halve("Workshops, maintenance, recovery (Atlas)", &w, 10.0), ["Workshops, maintenance,", "recovery (Atlas)"]);
        assert_eq!(halve("Unbreakable", &w, 10.0), ["Unbreakable"]);
    }

    /// Checks a chart of `tree`, its lines all of one relation: its marks stand as far apart as the chart spaces them,
    /// and each is reached by its line, which crosses no other mark. Returns where each mark was moved to.
    fn stand_clear<T>(tree: &[(usize, T)], svg: &str, boxes: &[[f64; 4]]) -> Vec<(f64, f64)> {
        let vb = viewbox(svg);
        // an individual's symbol is a group in its unit's, drawn to a scale
        let groups = svg.split("<g transform=\"translate(").skip(1).filter(|g| !g.split('>').next().unwrap().contains("scale"));
        let spots: Vec<(f64, f64)> = groups.take(tree.len()).map(|g| g.split(')').next().unwrap().split_once(',').unwrap()).map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap())).collect();
        for (i, b) in boxes.iter().enumerate() {
            for (j, a) in boxes[..i].iter().enumerate() {
                let apart = a[0] + a[2] + GAP < b[0] + 0.01 || b[0] + b[2] + GAP < a[0] + 0.01 || a[1] + a[3] + DROP < b[1] + 0.01 || b[1] + b[3] + DROP < a[1] + 0.01;
                assert!(apart, "units {j} and {i} are too close: {a:?} and {b:?}");
            }
        }
        let lines = &paths(svg)[0].1;
        let hung: Vec<usize> = (0..tree.len()).filter(|&i| tree[i].0 > 0).collect();
        assert_eq!(lines.len(), hung.len());
        for (i, (line, _)) in hung.into_iter().zip(lines) {
            let end = line[line.len() - 1];
            assert!((end.0 - spots[i].0 - 100.0).abs() < 0.02 && (end.1 - (boxes[i][1] + vb[1] - 5.0)).abs() < 0.02, "the line of unit {i} ends at {end:?}");
            let p = over(tree, i).unwrap();
            assert!((line[0].0 - spots[p].0 - 100.0).abs() < 0.02, "the line of unit {i} does not start under unit {p}");
            for s in line.windows(2) {
                let (l, r, t, b) = (s[0].0.min(s[1].0), s[0].0.max(s[1].0), s[0].1.min(s[1].1), s[0].1.max(s[1].1));
                for (k, m) in boxes.iter().enumerate().filter(|&(k, _)| k != p) {
                    assert!(r < m[0] + vb[0] || l > m[0] + m[2] + vb[0] || b < m[1] + vb[1] || t > m[1] + m[3] + vb[1], "the line of unit {i} crosses unit {k}");
                }
            }
        }
        spots
    }

    /// As much as a label's field holds, and a little more.
    pub(crate) const LONG: &str = "The rearguard holds the lower gate until the last of the column is through, falls back by sections to the second line, and there relieves the engineers, who are to bring down the vault behind them; no gun is to be left on the road, and the wounded go first.";

    /// A label of more letters than a line has is drawn whole, on as many lines as it takes, and what is under it goes down:
    /// no label meets another, or the frame, the pole or the arrow at any bearing, on any frame. One that a line has room
    /// for is drawn as it was before labels could be longer.
    #[test]
    fn long_labels_take_the_lines_they_need() {
        let letters = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        for (mode, lettering) in [("", "stonecraft"), ("", "military"), ("", "grenze"), ("", "norse"), ("40k", "imperial")] {
            let hand = hand(&|k: &str| match k { "mode" => mode, "lettering" => lettering, _ => "" }.into(), false);
            for small in [false, true] {
                for t in [LONG, &"W".repeat(300), &"i ".repeat(200), "Two guns\nOne wagon", "\n\nOne\n\n\n", " ", ""] {
                    let all = lines(t, hand, small);
                    assert_eq!(letters(&all.concat()), letters(&t.trim().chars().take(MAX_LABEL).collect::<String>()), "{lettering} {t:?}");
                    let (cap, room, pitch) = if small { (11.0, WRAP, 13.0) } else { (20.0, MEASURE, 24.0) };
                    let widest = all.iter().filter(|l| l.contains(' ')).map(|l| set(l, hand).1 * cap / 6.0).fold(0.0, f64::max);
                    // much text is a block that is wider than tall, and not a column as wide as a few words
                    let much = t.len() > MAX_TEXT && widest > 0.0;
                    assert!(all.iter().all(|l| l.chars().count() <= MAX_TEXT) && widest <= room * if much { 1.6 } else { 1.0 }, "{lettering}: {all:?}");
                    assert!(!much || all.len() as f64 * pitch < widest, "{lettering}: a column of {} lines, {widest} wide", all.len());
                }
                assert_eq!(lines("Two guns\nOne wagon", hand, small), ["Two guns", "One wagon"]);
                let short = &LONG[..MAX_TEXT];
                assert_eq!(lines(short, hand, small), if small { halve(short, &|l| set(l, hand).1 * 11.0 / 6.0, WRAP) } else { vec![short.to_string()] });
                assert_eq!(taller(lines(short, hand, small).len(), small), 0.0);
            }
        }
        let mut looks: Vec<Vec<(&str, &str)>> = FRAMES.iter().map(|f| vec![("folk", f.id)]).collect();
        looks.extend(imperial::SERVICES.iter().map(|f| vec![("mode", "40k"), ("folk", f.id)]));
        looks.extend(imperial::STANDINGS.iter().map(|s| vec![("mode", "40k"), ("style", "app6"), ("standing", s.0)]));
        for (n, look) in looks.iter().enumerate() {
            // the arrow to either side on every frame, and at one of the other bearings on each
            let round = ["", "0", "45", "135", "180", "225", "315"][n % 7];
            for (deg, small, long) in [("90", "", 1), ("270", "", 1), ("270", "1", 1), (round, "", 3), (round, "1", 2)] {
                let plain = [&look[..], &[("labels", "1"), ("command", if n % 2 == 0 { "1" } else { "" }), ("stack", if n % 3 == 0 { "4" } else { "1" }), ("direction", deg)]].concat();
                let untitled = |svg: &str| svg.split_once("</title>").unwrap().1.trim_end_matches("</svg>").to_string();
                let bare = untitled(&mark(&plain));
                let words: Vec<_> = LABELS.iter().enumerate().map(|(i, l)| (*l, if (i + n) % long == 0 { LONG } else { "Old Brokk" })).chain([("wrap", small), ("badge", "M0,0 L72,0 L72,48 L0,48 Z")]).collect();
                let svg = mark(&[&plain[..], &words].concat());
                check(&svg);
                let svg = untitled(&svg);
                let own = svg.strip_prefix(&bare).unwrap_or_else(|| panic!("{look:?}: the symbol itself is drawn otherwise"));
                let around = |p: &Path<'_>| p.1.iter().flat_map(|s| &s.0).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |e, p| [e[0].min(p.0), e[1].min(p.1), e[2].max(p.0), e[3].max(p.1)]);
                let (own, under): (Vec<_>, Vec<_>) = (paths(own).iter().map(around).collect(), paths(&bare).iter().map(around).collect());
                // the tail of a comma may hang between the letters of the line under it
                let meets = |a: &[f64; 4], b: &[f64; 4]| a[0] < b[2] && b[0] < a[2] && a[1] + 2.0 < b[3] && b[1] + 2.0 < a[3];
                for (i, a) in own.iter().enumerate() {
                    assert!(own[..i].iter().chain(&under).all(|b| !meets(a, b)), "{look:?} at {deg}, {long} {small}: line {i} at {a:?}");
                }
            }
        }
    }

    /// A chart with far more text than one can show, as a crafted link can hold, draws no more letters than the largest
    /// chart did before labels could be longer.
    #[test]
    fn a_crowded_chart_cuts_its_labels() {
        let text = ".".repeat(MAX_LABEL);
        let get = |k: &str| if LABELS.contains(&k) { text.clone() } else if k == "labels" { "1".into() } else { String::new() };
        let letters = |n: usize| {
            let units: Vec<Unit> = (0..n).map(|i| (usize::from(i > 0), &get as _)).collect();
            paths(&chart(&units).0).iter().filter(|p| !p.0.contains("stroke")).map(|p| p.1.len()).sum::<usize>()
        };
        assert_eq!(letters(100), 100 * LABELS.len() * MAX_LABEL);
        assert_eq!(letters(MAX_UNITS), MAX_UNITS * LABELS.len() * MAX_TEXT);
        // and says so
        let said = |n: usize| checks(&(0..n).map(|i| (usize::from(i > 0), &get as _)).collect::<Vec<Unit>>()).into_iter().map(|c| c.0).collect::<Vec<_>>();
        assert_eq!((said(100), said(MAX_UNITS)), (vec![], vec!["This chart has too much text. Labels are cut to 48 characters.".to_string()]));
        // labels that an image replaces take no room
        let replaced = |k: &str| if k == "image" { PNG.into() } else if k == "imageonly" { "1".into() } else { get(k) };
        assert!(!crowded(&vec![(0, &replaced as _); MAX_UNITS], &LABELS));
    }

    /// An individual is drawn in the symbol of its unit, small, its labels beside it, and nothing of the unit's own
    /// changes: it stands clear of all of that, the stacked copies, every label, the badge, the pole and the arrow at any
    /// bearing, and of the next individual, on every frame. A dashed line ties it to the unit's frame, past every label.
    #[test]
    fn individuals_stand_clear_in_their_unit() {
        let hero = [("icon", "hero"), ("labels", "1"), ("name", "Old Brokk"), ("notes", "Hero of the Eastern Gate"), ("motto", "Not one step"), ("size", "lone"), ("command", "1"), ("direction", "90"), ("pips", "9"), ("image", PNG)];
        let busy = [("labels", "1"), ("commander", "Thane Borri"), ("notes", "Oath-sworn"), ("throng", "3rd Throng"), ("motto", "Stone remembers"), ("deeds", "Hollow Pass"), ("badge", BADGE), ("stack", "4"), ("adjust", "both"), ("command", "1")];
        let wordy = [&[("notes", LONG), ("deeds", LONG)], &busy[..]].concat();
        let mut looks: Vec<Vec<(&str, &str)>> = FRAMES.iter().map(|f| vec![("folk", f.id)]).collect();
        looks.extend(imperial::SERVICES.iter().map(|f| vec![("mode", "40k"), ("folk", f.id)]));
        looks.extend(imperial::STANDINGS.iter().map(|s| vec![("mode", "40k"), ("style", "app6"), ("standing", s.0)]));
        fn read<'a>(pairs: &'a [&'a [(&'a str, &'a str)]]) -> impl Fn(&str) -> String + 'a {
            move |k| pairs.iter().flat_map(|p| p.iter()).find(|p| p.0 == k).map_or(String::new(), |p| p.1.to_string())
        }
        for look in &looks {
            for (more, deg) in [&busy[..0], &busy[..]].into_iter().flat_map(|more| (0..360).step_by(45).map(move |d| (more, d.to_string()))).chain([(&wordy[..], "90".into())]) {
                let (march, wrap) = ([("direction", deg.as_str())], [("wrap", if deg == "45" { "1" } else { "" }), ("deeds", if deg == "90" { LONG } else { "" })]);
                let (unit, first, second) = ([&look[..], more, &march], [&wrap[..], look, &hero], [&look[..], &hero[..3]]);
                let (unit, first, second) = (read(&unit), read(&first), read(&second));
                let (alone, (svg, boxes, _)) = (render(&unit), carry(&unit, &[&first, &second]));
                // a badge that the unit wears too is not drawn again beside the individual
                assert_eq!(svg, carry(&unit, &[&first, &|k: &str| if k == "badge" { unit(k) } else { second(k) }]).0);
                assert!(content(&svg).starts_with(content(&alone)), "{look:?}: the unit itself is drawn otherwise");
                assert_eq!(svg.matches("<image ").count(), 1, "{look:?}: the image of the individual");
                let (vb, sides) = (viewbox(&svg), boxes.iter().map(|b| [b[0], b[1], b[0] + b[2], b[1] + b[3]]).collect::<Vec<_>>());
                assert!(sides.iter().all(|b| b[0] > vb[0] && b[1] > vb[1] && b[2] < vb[0] + vb[2] && b[3] < vb[1] + vb[3]), "{look:?}: {boxes:?} in {vb:?}");
                assert!(sides.len() == 2 && sides[1][1] > sides[0][3] + 10.0, "{look:?}: {boxes:?}");
                // from the foot of the last frame of the stack down, and across to the individual's own frame
                let lines: Vec<_> = paths(&svg).into_iter().filter(|p| p.0.contains("\"10 6\"")).map(|p| p.1[0].0.clone()).collect();
                let far = if more.is_empty() { 0.0 } else { 27.0 };
                let frame: Vec<_> = points(frame_of(&unit).0.d).into_iter().map(|(x, y)| (x + far, y + far)).collect();
                let edge = frame.iter().fold(f64::MIN, |e, p| e.max(p.0));
                assert_eq!(lines.len(), 2);
                for (line, b) in lines.iter().zip(&sides) {
                    let [from, turn, to] = line[..] else { panic!("{line:?}") };
                    let foot = span(&frame, from.0).1;
                    assert!((0.0..4.0).contains(&(from.1 - foot)) && from.0 < edge && from.0 == turn.0 && from.1 < turn.1 && turn.1 == to.1, "{look:?}: {line:?}");
                    assert!((b[0]..b[0] + 60.0).contains(&to.0) && (b[1]..b[3]).contains(&to.1), "{look:?}: {line:?} to {b:?}");
                }
                for (attrs, subs) in paths(&alone) {
                    let r = attrs.split("stroke-width=\"").nth(1).map_or(0.0, |w| w.split('"').next().unwrap().parse::<f64>().unwrap() / 2.0);
                    let paint = subs.iter().flat_map(|s| &s.0).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |e, p| [e[0].min(p.0 - r), e[1].min(p.1 - r), e[2].max(p.0 + r), e[3].max(p.1 + r)]);
                    assert!(sides.iter().all(|b| paint[2] < b[0] || paint[0] > b[2] || paint[3] < b[1] || paint[1] > b[3]), "{look:?} {more:?} at {deg}: {paint:?} meets {boxes:?}");
                    let crossed = lines.iter().flat_map(|line| line.windows(2)).any(|s| paint[0] < s[1].0 && paint[2] > s[0].0 && paint[1] < s[1].1 && paint[3] > s[0].1);
                    assert!(paint[0] < edge || !crossed, "{look:?} {more:?} at {deg}: {paint:?} on {lines:?}");
                }
                // its labels keep to its box, clear of its symbol, the first of them its name
                let drawn = svg.rsplit("<g transform=").next().unwrap().split_once("</g>").unwrap().1;
                let name = paths(drawn)[0].1.iter().flat_map(|s| s.0.clone()).fold([f64::MAX, f64::MIN], |e, p| [e[0].min(p.0), e[1].max(p.0)]);
                assert!(name[0] > sides[1][0] + viewbox(&render(&|k: &str| if k == "labels" { String::new() } else { second(k) }))[2] * SMALL && name[1] < sides[1][2] + 1.0, "{look:?}: {name:?} in {boxes:?}");
            }
        }
    }

    /// A dragged symbol goes under the one it is dropped on, or beside it near an edge, as the units there stand, in a
    /// row or a column. It has no place off every symbol or in its own branch, and an individual only goes into a unit.
    #[test]
    fn a_dragged_symbol_goes_where_it_is_dropped() {
        let tree = [(0, "name=HQ"), (1, "name=Kell&labels=1&relation=embedded"), (1, "name=A&layout=vertical"), (2, "name=A1"), (2, "name=A2"), (1, "name=B"), (0, "name=X")];
        let boxes = grim_chart("mode=40k", &tree).2;
        let laid: Vec<_> = tree.iter().zip(&boxes).enumerate().map(|(i, (unit, rect))| (unit.0, Laid { rect: *rect, individual: i == 1, units: vec![i] })).collect();
        let dropped = |from: usize, at: usize, across: f64, down: f64, onto: bool| aim(&laid, &[from], (boxes[at][0] + boxes[at][2] * across, boxes[at][1] + boxes[at][3] * down), onto);
        for (from, at, across, down, want) in [
            // in a row: A and B, and the top units
            (3, 5, 0.5, 0.5, Some("under")),
            (3, 5, 0.0, 0.5, Some("left")),
            (3, 5, 1.0, 0.5, Some("right")),
            (5, 6, 0.0, 0.9, Some("left")),
            (0, 6, 0.5, 0.1, Some("under")),
            // in a column: A1 and A2
            (4, 3, 0.0, 0.5, Some("under")),
            (5, 3, 0.5, 0.0, Some("top")),
            (5, 4, 0.9, 1.0, Some("bottom")),
            // on itself, or a unit under it
            (2, 2, 0.5, 0.5, None),
            (2, 4, 0.5, 0.5, None),
            (0, 1, 0.5, 0.5, None),
            // on the unit it is under already
            (4, 2, 0.5, 0.5, None),
            // an individual, on another unit and on its unit, wherever in that one it was
            (1, 5, 0.0, 0.5, Some("under")),
            (1, 0, 0.1, 0.1, None),
            (1, 0, 0.9, 0.5, None),
        ] {
            assert_eq!(dropped(from, at, across, down, laid[from].1.individual), want.map(|side| (at, side)), "{} on {}", tree[from].1, tree[at].1);
        }
        assert_eq!((dropped(3, 5, 0.0, 0.5, true), dropped(3, 2, 0.0, 0.5, true)), (Some((5, "under")), None), "where units are only attached to one another");
        assert_eq!(dropped(3, 1, 0.5, 0.5, true), Some((0, "under")), "an individual takes none: its unit does");
        // between two units is beside the nearer of them, to the middle of the ground between them, and past them all is nowhere
        assert_eq!((boxes[5][0] - boxes[2][0] - boxes[2][2]).round(), GAP);
        let between = |x: f64| aim(&laid, &[3], (boxes[5][0] - GAP / 2.0 + x, boxes[5][1]), false);
        assert_eq!((between(-1.0), between(1.0)), (Some((2, "right")), Some((5, "left"))));
        assert_eq!(aim(&laid, &[3], (boxes[5][0], 9999.0), false), None);
        // units dragged on the other view's chart: here one is hidden, or they are apart, and one of them is under A already
        assert_eq!((dropped(9, 2, 0.5, 0.5, true), dropped(9, 0, 0.5, 0.9, true)), (Some((2, "under")), Some((0, "under"))));
        let several = |moved: &[usize], at: usize| aim(&laid, moved, (boxes[at][0] + 1.0, boxes[at][1] + 1.0), true).map(|to| to.0);
        assert_eq!([(&[3, 4][..], 2), (&[3, 5], 2), (&[3, 9], 2), (&[5, 2], 3), (&[3, 5], 5)].map(|(moved, at)| several(moved, at)), [None, Some(2), Some(2), None, None]);
    }

    /// A symbol that stands for the identical units of several formations takes each of them along within its formation.
    #[test]
    fn dragged_stacks_stay_in_their_formations() {
        // three battalions, each with two rifle companies, a and b, and a weapons company, w, with a team, t
        let units = [(0, "R"), (1, "1"), (2, "1a"), (2, "1b"), (2, "1w"), (3, "1t"), (1, "2"), (2, "2a"), (2, "2b"), (2, "2w"), (3, "2t")];
        let (battalions, rifles, weapons, teams) = ([1, 6], [2, 3, 7, 8], [4, 9], [5, 10]);
        for (moved, to, side, want) in [
            (&weapons[..], &rifles[..], "left", "0R 11 21w 31t 21a 21b 12 22w 32t 22a 22b"),
            (&rifles, &weapons, "right", "0R 11 21w 31t 21a 21b 12 22w 32t 22a 22b"),
            (&teams, &rifles, "right", "0R 11 21a 21b 21t 21w 12 22a 22b 22t 22w"),
            (&weapons, &rifles, "under", "0R 11 21a 31w 41t 21b 12 22a 32w 42t 22b"),
            (&teams, &battalions, "under", "0R 11 21a 21b 21w 21t 12 22a 22b 22w 22t"),
            // out of the battalions, in their order
            (&weapons, &[0], "under", "0R 11 21a 21b 12 22a 22b 11w 21t 12w 22t"),
            (&weapons, &battalions, "right", "0R 11 21a 21b 12 22a 22b 11w 21t 12w 22t"),
            (&weapons, &battalions, "left", "0R 11w 21t 12w 22t 11 21a 21b 12 22a 22b"),
            // into one of them
            (&[4], &rifles, "right", "0R 11 21a 21b 21w 31t 12 22a 22b 22w 32t"),
            (&rifles, &[9], "left", "0R 11 21w 31t 12 21a 21b 22a 22b 22w 32t"),
        ] {
            let order = reorder(&units, &spots(&units, moved, to, side));
            assert_eq!(order.iter().map(|o| format!("{}{}", o.0, units[o.1].1)).collect::<Vec<_>>().join(" "), want, "{moved:?} {side} {to:?}");
        }
    }

    /// A stack goes past the whole of the symbol beside it, and a unit past a whole stack, each within its formation.
    #[test]
    fn a_stack_changes_places_as_one() {
        let moved = |tree: &[(usize, &str)], at: usize, side: &str| {
            let beside = |units: &[Unit]| {
                arrange(units, |shown, places| {
                    let mut symbols: Vec<(usize, Vec<usize>)> = shown.iter().zip(places).map(|(u, p)| (u.0, p[..u.1("alike").parse().unwrap_or(1)].to_vec())).collect();
                    symbols.iter_mut().for_each(|s| s.1.sort());
                    let i = symbols.iter().position(|s| s.1.contains(&at)).unwrap();
                    let j = neighbour(&symbols, i, side == "left", |j| embedded(shown, j))?;
                    Some(reassign(units, &spots(units, &symbols[i].1, &symbols[j].1, side)).unwrap())
                })
            };
            list("", tree, beside).map(|order| order.iter().map(|o| tree[o.1].1.split('&').next().unwrap()[5..].to_string()).collect::<Vec<_>>().join(" "))
        };
        let regiment = [(0, "name=R&stacksubs=1"), (1, "name=1"), (1, "name=2"), (1, "name=3"), (1, "name=G&icon=cavalry")];
        assert_eq!((moved(&regiment, 1, "right"), moved(&regiment, 1, "left")), (Some("R G 1 2 3".into()), None));
        assert_eq!((moved(&regiment, 4, "left"), moved(&regiment, 4, "right")), (Some("R G 1 2 3".into()), None));
        // two battalions alike, each with two companies and guns
        let (guns, gunners) = ("name=1G&icon=cavalry", "name=2G&icon=cavalry");
        let brigade = [(0, "name=B&stacksubs=1"), (1, "name=1"), (2, "name=1a"), (2, "name=1b"), (2, guns), (1, "name=2"), (2, "name=2a"), (2, "name=2b"), (2, gunners)];
        assert_eq!(moved(&brigade, 2, "right"), Some("B 1 1G 1a 1b 2 2G 2a 2b".into()));
    }

    /// Units that move, and those attached to them, stay attached to the same units, by a longer name where the one there was
    /// would mean another unit. Where no name tells the two apart nothing moves, and the message says why.
    #[test]
    fn attachments_outlast_a_move() {
        let regiment = |to| [(0, "name=Regt"), (1, "name=1st Bn"), (2, "name=A Coy"), (3, "name=1st Plt"), (2, "name=B Coy"), (3, "name=1st Plt"), (1, "name=2nd Bn"), (2, "name=A Coy"), (3, "name=1st Plt"), (1, to)];
        let moved = |to: &'static str, unit: usize, spot: Spot| {
            let order = list("", &regiment(to), |units| reassign(units, &[(unit, spot)]));
            order.map(|order| order.into_iter().find(|o| o.1 == 9).unwrap().2)
        };
        let mortars = "name=Mortars&attachedto=1st Plt, A Coy";
        // where the first of two such platoons stays the first, its name does for it, and gets longer where it does not
        assert_eq!(moved(mortars, 6, Spot::Before(1)), Ok("1st Plt, A Coy, 1st Bn".into()));
        assert_eq!(moved("name=Mortars&attachedto=1st plt, a coy, 2nd bn", 6, Spot::Before(1)), Ok("1st Plt, A Coy, 2nd Bn".into()));
        // a platoon that moves takes its new name along
        assert_eq!(moved(mortars, 3, Spot::Under(6)), Ok("1st Plt, 2nd Bn".into()));
        assert_eq!(moved("name=Mortars&attachedto=B Coy", 4, Spot::Under(6)), Ok("B Coy".into()));
        // under a company that has one of the same name it could not be told from that one, before it or after it
        let why = "Not moved. Two units there would have the designation \"1st Plt\", and Mortars is attached to one of them. Rename one of them first.";
        assert_eq!(moved(mortars, 3, Spot::Under(4)), Err(why.into()));
        assert_eq!(moved("name=Mortars&attachedto=1st Plt, B Coy", 3, Spot::Before(5)), Err(why.into()));
        // which is no matter where no unit is attached to either, and neither is a name that no unit has
        assert_eq!((moved("name=Mortars", 3, Spot::Under(4)), moved("name=Mortars&attachedto=C Coy", 3, Spot::Under(4))), (Ok("".into()), Ok("".into())));
        // a unit moved under the one that is attached to it is left for `checks` to list
        assert_eq!(moved("name=Mortars&attachedto=B Coy", 4, Spot::Under(9)), Ok("B Coy".into()));
        // nor does a move leave a unit attached to an individual, which one so marked becomes once it has a parent unit and no
        // subordinates: where its last one leaves it, or it leaves the top of the chart
        let hero = "name=Sgt Kell&relation=embedded";
        let marked = |to: &str, moved: usize, spot: Spot| list("", &[(0, "name=Regt"), (1, hero), (2, "name=A Sqn"), (1, to), (0, "name=Capt Voss&relation=embedded")], |units| reassign(units, &[(moved, spot)]));
        let why = |name: &str| Err(format!("Not moved. Mortars is attached to {name}, which would become an embedded individual. Change the command relationship of {name} first."));
        assert_eq!(marked("name=Mortars&attachedto=Sgt Kell", 2, Spot::Under(0)), why("Sgt Kell"));
        assert_eq!(marked("name=Mortars&attachedto=Capt Voss", 4, Spot::Under(0)), why("Capt Voss"));
        assert!(marked("name=Mortars", 2, Spot::Under(0)).is_ok() && marked("name=Mortars&attachedto=Sgt Kell", 2, Spot::Under(1)).is_ok());
        // two designations that differ only in the case of their letters are one, in any alphabet, and both are offered with
        // their parent units; an individual's is no unit's
        let greek = [(0, "name=Regt"), (1, "name=1st Bn"), (2, "name=Λόχος"), (2, "name=B Coy"), (1, "name=2nd Bn"), (2, "name=ΛΌΧΟΣ"), (3, "name=B Coy&relation=embedded")];
        assert_eq!(list("", &greek, calls)[2..], ["Λόχος, 1st Bn", "B Coy", "2nd Bn", "ΛΌΧΟΣ, 2nd Bn", "B Coy"]);
    }

    /// Units stay attached to the same units when others are deleted or added, and are attached to none once theirs is deleted.
    #[test]
    fn attachments_outlast_units_deleted_and_added() {
        // the chart after an edit that puts `new` units in the place of `gone`, as "depth name>attached to", its hosts checked
        let after = |tree: &[(usize, &str)], gone: std::ops::Range<usize>, new: &[(usize, &str)]| {
            let was = list("", tree, hosts);
            let mut units = tree.to_vec();
            units.splice(gone.clone(), new.to_vec());
            let now = shift(&was, gone, new.len());
            let written = list("", &units, |units| addresses(units, &now));
            // as the page writes them: a unit that has none keeps its text
            let units: Vec<(usize, String)> = units.iter().zip(&written).map(|(u, to)| (u.0, if to.is_empty() { u.1.into() } else { format!("{}&attachedto={to}", u.1) })).collect();
            let hosts = list("", &units, hosts);
            for (i, host) in now.iter().enumerate().filter(|(_, host)| host.is_some()) {
                assert_eq!(hosts[i], *host, "{units:?}");
            }
            (now, written)
        };
        // the company that the mortars are attached to is deleted, and another regiment has one of the same name
        let division = [(0, "name=Div"), (1, "name=1st Regt"), (2, "name=A Coy"), (2, "name=Mortars&attachedto=A Coy"), (1, "name=2nd Regt"), (2, "name=A Coy"), (2, "name=Guns&attachedto=A Coy")];
        let (now, written) = after(&division, 2..3, &[]);
        assert_eq!((now, written.concat().as_str()), (vec![None, None, None, None, None, Some(4)], "A Coy"));
        // and one ahead of the attached unit and its host
        assert_eq!(after(&division, 1..4, &[]).0, [None, None, None, Some(2)]);
        // a copy of the vanguard is added nearer to the miners than their own
        let throng = [(0, "name=Throng"), (1, "name=Karaz"), (2, "name=Miners&attachedto=Vanguard"), (1, "name=Kadrin"), (2, "name=Vanguard")];
        let (now, written) = after(&throng, 3..3, &[(2, "name=Vanguard"), (3, "name=Slayers&attachedto=Miners")]);
        assert_eq!((now, written[2].as_str()), (vec![None, None, Some(6), None, None, None, None], "Vanguard, Kadrin"));
        // beside a copy of its regiment no text names the company alone: one that names it first is written, not a shorter one
        // that would name the 1st Regiment's
        let twins = [(0, "name=Div"), (1, "name=1st Regt"), (2, "name=1st Bn"), (3, "name=A Coy"), (1, "name=2nd Regt"), (2, "name=1st Bn"), (3, "name=A Coy"), (1, "name=Guns&attachedto=A Coy, 1st Bn, 2nd Regt")];
        let (now, written) = after(&twins, 7..7, &[(1, "name=2nd Regt"), (2, "name=1st Bn"), (3, "name=A Coy")]);
        assert_eq!((now[10], written[10].as_str()), (Some(6), "A Coy, 1st Bn, 2nd Regt"));
        // where two brigades are alike down to their sections, it takes the designation of every unit up to the brigade
        let brigade = |name| [(1, name), (2, "name=1st Regt"), (3, "name=1st Bn"), (4, "name=A Coy"), (5, "name=1st Plt"), (6, "name=1st Sect")];
        let (one, two, section) = (brigade("name=1st Bde"), brigade("name=2nd Bde"), "1st Sect, 1st Plt, A Coy, 1st Bn, 1st Regt, 2nd Bde");
        let guns = format!("name=Guns&attachedto={section}");
        let alike = [&[(0, "name=Div")][..], &one, &two, &[(1, guns.as_str())]].concat();
        let (now, written) = after(&alike, 14..14, &[(1, "name=HQ")]);
        assert_eq!((now[13], written[13].as_str()), (Some(12), section));
        // a unit that its last subordinate leaves an individual was not deleted: what names it now names no other unit
        let kell = [(0, "name=Div"), (1, "name=1st Regt"), (2, "name=Kell&relation=embedded"), (3, "name=A Sqn"), (2, "name=Mortars&attachedto=Kell"), (1, "name=2nd Regt"), (2, "name=Kell")];
        let mut left = [kell[0], kell[1], kell[2], kell[4], kell[5], kell[6]];
        let written = list("", &left, |units| addresses(units, &shift(&list("", &kell, hosts), 3..4, 0)));
        assert_eq!(written, ["", "", "", "Kell, 1st Regt", "", ""]);
        left[3].1 = "name=Mortars&attachedto=Kell, 1st Regt";
        assert_eq!(list("", &left, hosts), [None; 6]);
        // where another division has a unit of the same name in a regiment of the same name, each text names one or the other:
        // the longest is written
        let copied = [&left[..], &[kell[0], kell[1], kell[6]]].concat();
        let to = |tree: &[(usize, &str)]| list("", tree, |units| addresses(units, &[None, None, None, Some(2)])).swap_remove(3);
        assert_eq!(to(&copied), "Kell, 1st Regt, Div");
        // and no unit above it where it needs none: they may be renamed before it is a unit again, and has its mortars back
        left[5].1 = "name=Voss";
        assert_eq!(to(&left), "Kell");
    }

    /// A force has one strength in both views: a battalion that states 500 covers a company that gives none, and only what
    /// joins it can leave its strength open.
    #[test]
    fn a_stated_strength_covers_its_own_units() {
        for (joins, total) in [("20", "520"), ("20+", "520+"), ("", "500+")] {
            let tree = [(0, "name=Regiment".into()), (1, "name=Battalion&count=500&override=1".into()), (2, "name=Rifles".into()), (1, format!("name=Mortars&count={joins}&attachedto=Battalion"))];
            for view in ["", "view=deployment"] {
                assert_eq!(list(view, &tree, |units| arrange(units, |list, _| shown(list, &tallies(list), 0).0)), total, "{view}");
            }
        }
        let reads = |tree: &[(usize, &str)], i: usize, reads: &str| assert_eq!(list("mode=40k&view=deployment", tree, |units| arrange(units, |list, _| shown(list, &tallies(list), i).0)), reads, "{tree:?}");
        // an individual is in no total, so it adds no mark, to a stated strength or a calculated one
        reads(&[(0, "name=A&count=100"), (0, "name=B"), (1, "attachedto=A&relation=embedded")], 0, "100");
        reads(&[(0, "name=A"), (1, "count=100"), (0, "name=B"), (1, "count=30?&attachedto=A&relation=embedded")], 0, "100");
        // one that joins with a strength it states covers its own units too, wherever they are under it
        reads(&[(0, "name=A&count=100"), (0, "name=B&count=100&override=1&attachedto=A"), (1, "name=C"), (1, "attachedto=C")], 0, "200");
        reads(&[(0, "name=A&count=100"), (0, "name=B&count=100+&override=1&attachedto=A"), (1, "count=100")], 0, "200+");
        // a unit of its own has not joined it, whether it moves within it or comes with one that has
        reads(&[(0, "name=A&count=100"), (1, "count=100&override=1"), (2, "count=30?&attachedto=A")], 0, "100");
        reads(&[(0, "name=A&count=100"), (1, "attachedto=B"), (0, "name=B&count=20&attachedto=A")], 0, "120");
        // 7 that join one of two are 3 and a half for each
        reads(&[(0, "stack=2"), (1, "name=A&count=100"), (2, "count=30?"), (0, "count=7&attachedto=A")], 1, "103?");
        // a strength of 0 that is stated stays, but where as many have left as it states, what remains is counted
        reads(&[(0, "name=A&count=0&override=1"), (1, "count=20+"), (0, "attachedto=A")], 0, "0+");
        reads(&[(0, "name=A&count=50"), (1, "count=80&attachedto=B"), (1, "count=20"), (0, "name=B")], 0, "20");
    }

    /// Deleting the unit before a host keeps the attachment, and a name means the nearest unit called so.
    #[test]
    fn attachments_keep_to_the_nearest() {
        assert_eq!(shift(&[None, None, None, Some(2)], 1..2, 0), [None, None, Some(1)]);
        let tree = [(0, "name=Div"), (1, "name=1st Regt"), (2, "name=A Coy"), (1, "name=2nd Regt"), (2, "name=A Coy"), (2, "name=1st Bn"), (3, "name=Guns&attachedto= A Coy ")];
        assert_eq!(list("", &tree, hosts)[6], Some(4));
    }

    /// The key says that a list of equipment was cut short, keeps the HQ of a unit that has only attached units under it, and
    /// explains stacked frames where the only stack is of two.
    #[test]
    fn the_key_leaves_nothing_out() {
        assert_eq!(listed(&kit_of("1 a, 2 b, 3 c"), 2), "1 a, 2 b, and more");
        let guard = [(0, "name=Guard&hqcount=5"), (0, "name=Battalion"), (1, "name=Mortars&count=30&attachedto=Guard")];
        assert_eq!(list("view=deployment", &guard, |units| arrange(units, |list, _| list[0].1("hqcount"))), "5");
        assert!(list("mode=40k&style=app6&legend=1", &[(0, "folk=guard&icon=infantry&stack=2")], |u| legend(u, style(u[0].1)).0.iter().any(|i| i.3 == MARKS[3])));
    }

    /// On the deployment chart a unit is attached to the unit it is dropped on, by a name that means no other, each of a
    /// stack to one in the formation it is drawn in, and to none if it is assigned to that unit.
    #[test]
    fn units_are_attached_where_they_are_dropped() {
        let dropped = |tree: &[(usize, &str)], moved: &[usize], to: &[usize]| list("", tree, |units| attach(units, moved, to)).map(|said| said.into_iter().map(|s| s.1).collect::<Vec<_>>().join(" | "));
        let regiment = |first, second| [(0, "name=Regt"), (1, "name=1st Bn"), (2, "name=A Coy"), (3, "name=1st Plt"), (1, "name=2nd Bn"), (2, "name=A Coy"), (3, "name=1st Plt"), (1, "name=Mortars"), (2, first), (2, second), (1, "")];
        // two mortar platoons drawn in a battalion each, either way round: each goes to the company of that battalion
        let (one, two) = ("name=1st Mortars&attachedto=1st Bn", "name=2nd Mortars&attachedto=2nd Bn");
        assert_eq!(dropped(&regiment(one, two), &[8, 9], &[2, 5]), Ok("A Coy, 1st Bn | A Coy, 2nd Bn".into()));
        let (one, two) = ("name=1st Mortars&attachedto=2nd Bn", "name=2nd Mortars&attachedto=1st Bn");
        let tree = regiment(one, two);
        assert_eq!(dropped(&tree, &[8, 9], &[2, 5]), Ok("A Coy, 2nd Bn | A Coy, 1st Bn".into()));
        assert_eq!(dropped(&tree, &[8, 9], &[3, 6]), Ok("1st Plt, A Coy, 2nd Bn | 1st Plt, A Coy, 1st Bn".into()));
        assert_eq!(dropped(&tree, &[8, 9], &[7]), Ok(" | ".into()), "back to the company they are assigned to");
        // not to a unit without a designation, to either of two that share theirs, or to a unit under it
        let twins = [(0, "name=Regt"), (1, "name=A"), (1, "name=A"), (1, "name=B&attachedto=C"), (1, "name=C"), (2, "name=D&attachedto=B"), (1, "")];
        for to in [1, 2, 6] {
            assert_eq!(dropped(&twins, &[3], &[to]), Err("Not attached. The unit you dropped it on needs a designation that no other unit has."));
        }
        assert_eq!(dropped(&twins, &[4], &[5]), Err("Not attached. A unit can't be attached to one of its subordinates."));
    }

    /// Dice for the tests' charts: the same throws every time. Each throw is under `n`.
    pub(crate) fn dice(mut seed: u64) -> impl FnMut(usize) -> usize {
        move |n| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % n
        }
    }

    /// The units under a unit stand side by side or in one column, as the unit asks or else the chart, with all
    /// that is under them clear of one another; one alone stands straight below; and where nobody asks, only the
    /// lowest level is in columns. Top units stand in one row, each with ground of its own for all that is under it.
    /// An individual has no place among them: it is in the box of its unit.
    #[test]
    fn units_stand_as_they_are_laid_out() {
        let marks = ["icon=infantry&size=company&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAASwAAAIB", "icon=armour&size=regiment&stack=3&labels=1&name=Ironguard of the Eastern Gate", "icon=recon&command=1&warband=1&feint=1&labels=1&count=600&wargear=Great axes&notes=Oath-sworn", "size=squad&pips=9&direction=200", "labels=1&deeds=Hollow Pass&location=Grid 38", "size=army&labels=1&name=Ironguard&stack=2&imageonly=1&image=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAASwAAAIB"];
        let mut throw = dice(7);
        for round in 0..90 {
            let mut tree = vec![(0, "icon=infantry&size=army".to_string())];
            while tree.len() < 3 + round / 4 {
                let depth = if round % 2 == 1 && throw(6) == 0 { 0 } else { 1 + throw(tree[tree.len() - 1].0 + 1) };
                let relation = if throw(5) == 0 { "&relation=embedded" } else { "" };
                tree.push((depth, format!("{}{relation}&layout={}", marks[throw(marks.len())], ["", "", "horizontal", "vertical", "sideways"][throw(5)])));
            }
            let flow = ["", "horizontal", "vertical"][round % 3];
            let drawn: Vec<(usize, &str)> = tree.iter().map(|u| (u.0, u.1.as_str())).collect();
            let (svg, _, boxes, _) = grim_chart(&format!("mode=40k&style=app6&flow={flow}"), &drawn);
            let individual: Vec<bool> = list("", &tree, |units| (0..units.len()).map(|i| embedded(units, i)).collect());
            for (i, b) in boxes.iter().enumerate().filter(|b| individual[b.0]) {
                let unit = boxes[over(&tree, i).unwrap()];
                assert!(b[0] > unit[0] && b[1] > unit[1] && b[0] + b[2] < unit[0] + unit[2] && b[1] + b[3] < unit[1] + unit[3], "round {round}: individual {i} is not in its unit");
            }
            let boxes: Vec<[f64; 4]> = boxes.into_iter().zip(&individual).filter(|b| !b.1).map(|b| b.0).collect();
            let tree: Vec<(usize, String)> = tree.into_iter().zip(&individual).filter(|u| !u.1).map(|u| u.0).collect();
            let spots = stand_clear(&tree, &svg, &boxes);
            let tops: Vec<usize> = (0..tree.len()).filter(|&i| tree[i].0 == 0).collect();
            for w in tops.windows(2) {
                let right = boxes[w[0]..w[1]].iter().map(|b| b[0] + b[2]).fold(f64::MIN, f64::max);
                let left = boxes[w[1]..branch(&tree, w[1])].iter().map(|b| b[0]).fold(f64::MAX, f64::min);
                assert!(right + APART < left + 0.01 && spots[w[0]].1 == spots[w[1]].1, "round {round}: the commands of units {} and {} are not side by side", w[0], w[1]);
            }
            for i in 0..tree.len() {
                let under: Vec<usize> = under(&tree, i).collect();
                let way = tree[i].1.rsplit('=').next().filter(|w| LAYOUTS.iter().any(|l| l.0 == *w)).unwrap_or(flow);
                let (first, last) = (under.first().map_or(spots[i], |&j| spots[j]), under.last().map_or(spots[i], |&j| spots[j]));
                if under.len() < 2 {
                    assert!((first.0 - spots[i].0).abs() < 0.02, "round {round}: the one unit under {i} is not straight below it");
                } else if way == "vertical" {
                    assert!(under.windows(2).all(|w| spots[w[0]].0 == spots[w[1]].0 && spots[w[0]].1 < spots[w[1]].1), "round {round}: the units under {i} are not in one column");
                    // set in to the right where any of them has units under it, so that the levels show
                    let nested = branch(&tree, i) > i + 1 + under.len();
                    assert!(if nested { first.0 > spots[i].0 + 75.0 } else { (first.0 - spots[i].0).abs() < 0.02 }, "round {round}: the column under {i} is out of place");
                } else if way == "horizontal" || !stacked(&tree, i) {
                    assert!(under.windows(2).all(|w| spots[w[0]].0 < spots[w[1]].0), "round {round}: the units under {i} are not side by side");
                    assert!((first.0 + last.0 - 2.0 * spots[i].0).abs() < 0.03, "round {round}: unit {i} does not stand midway over its own");
                }
            }
        }
    }

    /// A stack far longer than the rest of its chart is wrapped into columns, its marks still apart and
    /// each reached by its line, which crosses no other mark; and the key stands clear of every mark.
    #[test]
    fn long_stack_wraps_and_key_stands_clear() {
        let mut tree = vec![(0, "folk=guard&icon=armour&size=regiment&labels=1&name=Regiment&commander=Colonel Tarrow")];
        tree.push((1, "folk=guard&icon=personnel&size=company&labels=1&name=Headquarters&hqcount=4"));
        tree.extend([(2, "folk=guard&icon=signals&size=section&labels=1&name=Staff cell&commander=Lt. Abel&count=10&wargear=Vox"); 12]);
        tree.push((1, "folk=guard&icon=armour&size=battalion&labels=1&name=1st Battalion&hqkit=1 Leman Russ"));
        tree.extend([(2, "folk=guard&icon=armour&size=platoon&labels=1&name=Sqn&count=15&wargear=3 Leman Russ"); 2]);
        let look = "mode=40k&style=app6&display=org";
        let (svg, size, boxes, _) = grim_chart(look, &tree);
        let mut columns: Vec<f64> = stand_clear(&tree, &svg, &boxes)[2..14].iter().map(|s| s.0).collect();
        columns.dedup();
        assert_eq!(columns.len(), 3, "twelve staff cells against a stack of two stand in three columns: {columns:?}");
        // the key keeps every mark where it was, inside the chart's width, and none of its words or rules lies on a mark
        let (keyed, size_k, boxes_k, _) = grim_chart(&format!("{look}&legend=1"), &tree);
        assert!(size_k[0] == size[0] && size_k[1] > size[1], "{size:?} {size_k:?}");
        assert!(boxes.iter().zip(&boxes_k).all(|(a, b)| (0..4).all(|k| (a[k] - b[k]).abs() < 0.02)));
        // and so it is with the key of a single unit, which is wider than the unit
        let alone = grim_chart(&format!("{look}&legend=1"), &tree[..1]);
        for (keyed, boxes) in [(&keyed, &boxes_k), (&alone.0, &alone.2)] {
            let vb = viewbox(keyed);
            let at = keyed.match_indices("<g transform=\"translate(").nth(boxes.len()).unwrap().0;
            let (kx, ky) = keyed[at + 24..].split(')').next().unwrap().split_once(',').map(|(x, y)| (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap())).unwrap();
            let mut words = keyed[at..].to_string();
            while let Some(start) = words[1..].find("<g ").map(|s| s + 1) {
                let stop = words[start..].find("</g>").unwrap() + start + 4;
                words.replace_range(start..stop, "");
            }
            let marks: Vec<[f64; 4]> = boxes.iter().map(|b| [b[0] + vb[0], b[1] + vb[1], b[0] + b[2] + vb[0], b[1] + b[3] + vb[1]]).collect();
            let drawn: Vec<(f64, f64)> = paths(&words).into_iter().flat_map(|p| p.1).flat_map(|s| s.0).collect();
            assert!(drawn.len() > 100, "the key has words and rules");
            for (x, y) in drawn.into_iter().map(|(x, y)| (x + kx, y + ky)) {
                assert!(x > vb[0] && y > vb[1] && x < vb[0] + vb[2] && y < vb[1] + vb[3], "({x}, {y}) is outside the picture");
                assert!(!marks.iter().any(|m| x > m[0] && x < m[2] && y > m[1] && y < m[3]), "({x}, {y}) of the key lies on a mark");
            }
        }
        // it stands where it leaves the chart least tall: under the right, the short side, or wider than all, under the middle
        let taken = [[0.0, 0.0, 100.0, 1000.0], [400.0, 0.0, 100.0, 200.0]];
        let at = |kw: f64| place(&taken, [0.0, 500.0, 1000.0], 100.0, |_| (String::new(), kw, 50.0)).1;
        assert_eq!(at(200.0)[..2], [300.0, 200.0 + 2.0 * DROP]);
        assert_eq!(at(600.0)[..2], [-50.0, 1000.0 + 2.0 * DROP]);
    }

    /// `cargo test gallery -- --ignored` writes target/gallery.html: every folk against a spread
    /// of options, and a chart in every look, to look over after changing the artwork or the layout.
    #[test]
    #[ignore]
    fn gallery() {
        let looks = [
            "icon=foot&mod1=shields&mod2=veteran&size=regiment&labels=1&name=Ironguard&throng=3rd Throng",
            "icon=cavalry&size=company&command=1&direction=90&labels=1&name=Outriders&adjust=reinforced",
            "icon=bows&size=cohort&warband=1&feint=1&labels=1&count=600&standing=neutral",
            "icon=brutes&status=destroyed&stack=3&adjust=both&labels=1&name=Stone trolls&standing=foe",
            "icon=beasts&status=expected&size=band&standing=foe&fill=dark&direction=0",
            "icon=monster&size=lone&fill=none&standing=unknown&status=bloodied&command=1",
            "inscription=IRON&fill=custom&colour=#c9a227&mod1=runic&mod2=heavy&size=alliance&warband=1",
            "icon=lord&command=1&warband=1&feint=1&size=army&direction=200&stack=2&adjust=reduced&labels=1&count=1,250&sighted=Dawn&location=East gate&wargear=Great axes&name=Ironguard&commander=Thane Borri&notes=Oath-sworn&throng=3rd Throng",
        ];
        let mut html = String::from("<body style='margin:8px;background:#efe6d0;display:flex;flex-wrap:wrap;gap:10px;align-items:center'>");
        for look in looks {
            for frame in FRAMES {
                let m: HashMap<&str, &str> = look.split('&').filter_map(|p| p.split_once('=')).chain([("folk", frame.id), ("scale", "70")]).collect();
                html += &render(&|k| m.get(k).copied().unwrap_or("").to_string());
            }
            html += "<hr style='flex-basis:100%;margin:0;border:0;border-top:1px solid #cdbfa5'>";
        }
        // every icon, then every mark above and below
        for a in ICONS {
            html += &mark(&[("icon", a.id), ("scale", "70")]);
        }
        html += "<hr style='flex-basis:100%;margin:0;border:0;border-top:1px solid #cdbfa5'>";
        for (m1, m2) in MOD1.iter().map(Some).chain(std::iter::repeat(None)).zip(MOD2) {
            html += &mark(&[("icon", "foot"), ("mod1", m1.map_or("", |a| a.id)), ("mod2", m2.id), ("scale", "70")]);
        }
        for look in LOOKS {
            html += &format!("<p style='flex-basis:100%;margin:0;font:14px sans-serif'>{}</p>", look.label);
            html += &grim_chart(&format!("style={}&title=The Throng of Duragrim&marking=Hold archive&footer=Stone remembers&scale=40", look.id), &THRONG).3;
        }
        for other in ["military", "grenze", "norse"] {
            html += &format!("<p style='flex-basis:100%;margin:0;font:14px sans-serif'>The first look again, in the {other} lettering</p>");
            html += &grim_chart(&format!("lettering={other}&title=The Throng of Duragrim&marking=Hold archive&footer=Stone remembers&scale=40"), &THRONG).3;
        }
        std::fs::write("target/gallery.html", html).unwrap();

        // the 40k mode: every icon and every mark in a NATO frame and in the first service's, every
        // service, and the army above in every look
        let mut html = String::from("<body style='margin:8px;background:#777;display:flex;flex-wrap:wrap;gap:10px;align-items:center'>");
        let tile = |pairs: &[(&str, &str)]| {
            let m: HashMap<&str, &str> = pairs.iter().copied().chain([("mode", "40k"), ("scale", "60")]).collect();
            let get = |k: &str| m.get(k).copied().unwrap_or("").to_string();
            dress(&render(&get), &get)
        };
        for a in imperial::ICONS {
            html += &tile(&[("icon", a.id), ("style", "app6")]);
            html += &tile(&[("icon", a.id), ("style", "app6"), ("standing", "hostile")]);
            html += &tile(&[("icon", a.id)]);
        }
        html += "<hr style='flex-basis:100%'>";
        for (m1, m2) in imperial::MOD1.iter().map(Some).chain(std::iter::repeat(None)).zip(imperial::MOD2) {
            html += &tile(&[("icon", "infantry"), ("mod1", m1.map_or("", |a| a.id)), ("mod2", m2.id), ("style", "app6")]);
        }
        html += "<hr style='flex-basis:100%'>";
        for f in imperial::SERVICES {
            html += &tile(&[("folk", f.id), ("icon", "infantry"), ("mod1", "vox"), ("mod2", "veteran"), ("size", "regiment"), ("command", "1")]);
        }
        for look in imperial::STYLES {
            html += &format!("<hr style='flex-basis:100%'><p style='flex-basis:100%;margin:0;font:14px sans-serif;color:#fff'>{}</p>", look.label);
            html += &grim_chart(&format!("mode=40k&style={}&title=Taros Campaign&marking=Vermillion&footer=Only in death does duty end&scale=40", look.id), &ARMY).3;
        }
        for other in ["military", "stonecraft"] {
            html += &format!("<hr style='flex-basis:100%'><p style='flex-basis:100%;margin:0;font:14px sans-serif;color:#fff'>The first look again, in the {other} lettering</p>");
            html += &grim_chart(&format!("mode=40k&lettering={other}&title=Taros Campaign&marking=Vermillion&footer=Only in death does duty end&scale=40"), &ARMY).3;
        }
        std::fs::write("target/gallery40k.html", html).unwrap();
    }

    /// A livery cuts the field where it says, on a frame of one closed ring and on the frames that are
    /// not (T7), and hatching is cut to the part it lies over.
    #[test]
    fn livery_divides_the_field() {
        let area = |p: &[(f64, f64)]| (0..p.len()).map(|i| p[i].0 * p[(i + 1) % p.len()].1 - p[(i + 1) % p.len()].0 * p[i].1).sum::<f64>().abs() / 2.0;
        let cut = |d: &str, id: &str, b: [f64; 4]| -> f64 {
            let field = rings(d);
            division(id, b).iter().flat_map(|planes| field.iter().map(|r| area(&planes.iter().fold(r.clone(), |r, &(o, n)| clip(&r, o, n))))).sum()
        };
        // the friend box is 150 by 100; a bend a third of its height wide runs from corner to corner
        let friend = [25.0, 50.0, 175.0, 150.0];
        for (id, want) in [("perpale", 7500.0), ("perfess", 7500.0), ("quarterly", 7500.0), ("pale", 5000.0), ("fess", 5000.0), ("chief", 5000.0), ("nothing", 0.0)] {
            let got = cut(imperial::APP6[0].d, id, friend);
            assert!((got - want).abs() < 0.01, "{id}: {got}");
        }
        for id in ["bend", "bendsinister"] {
            let got = cut(imperial::APP6[0].d, id, friend);
            assert!((3000.0..6000.0).contains(&got), "{id}: {got}");
        }
        // upright lines 8 apart across the box, from x 32 to 168, each its full height
        let lines = hatching(&rings(imperial::APP6[0].d), (0.0, 1.0), 8.0);
        assert_eq!(lines.matches('M').count(), 18, "{lines}");
        assert!(lines.contains("M32,50 L32,150 ") && lines.contains("M168,50 L168,150 "), "{lines}");
        // the spirits' frame is cut through its closed copy, and the coalition's back plate is a ring of its own
        assert_eq!(rings(FRAMES.iter().find(|f| f.id == "spirit").unwrap().d).len(), 1);
        assert_eq!(rings(FRAMES.iter().find(|f| f.id == "coalition").unwrap().d).len(), 2);
        // every livery on every frame of both modes, alone and stacked, marks out a part of the field in the second
        // colour, and the hatching over it is drawn
        let mut looks: Vec<(&Frame, Vec<(&str, &str)>)> = FRAMES.iter().map(|f| (f, vec![("folk", f.id)])).collect();
        looks.extend(imperial::SERVICES.iter().map(|f| (f, vec![("mode", "40k"), ("folk", f.id)])));
        looks.extend(imperial::APP6.iter().zip(imperial::STANDINGS).map(|(f, s)| (f, vec![("mode", "40k"), ("style", "app6"), ("standing", s.0)])));
        for (f, look) in &looks {
            let pts = points(f.d);
            let b = pts.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]);
            for (id, _) in LIVERIES {
                assert!(cut(f.d, id, b) > 500.0, "{} {id}", f.id);
                for stack in ["1", "4"] {
                    let svg = mark(&[&look[..], &[("livery", id), ("colour2", "#123456"), ("hatch", "crossed"), ("stack", stack)]].concat());
                    check(&svg);
                    let n = stack.parse::<usize>().unwrap();
                    assert_eq!(svg.matches("fill=\"#123456\"").count(), n, "{} {id}", f.id);
                    assert_eq!(svg.matches("stroke-width=\"1.5\"").count(), n, "{} {id}", f.id);
                }
            }
        }
    }

    /// A heading of a gallery, and a mark in it on its paper.
    fn head(words: &str) -> String {
        format!("<p style='flex-basis:100%;margin:8px 0 0;font:14px sans-serif;color:#fff'>{words}</p>")
    }

    fn tile(pairs: &[(&str, &str)]) -> String {
        let svg = mark(&[pairs, &[("scale", "50")]].concat());
        check(&svg);
        dress(&svg, &|k| pairs.iter().rfind(|p| p.0 == k).map_or(String::new(), |p| p.1.into()))
    }

    /// `cargo test gallery -- --ignored` also writes target/own-colours.html: every livery, rim, charge
    /// and hatching on a spread of frames of both modes, the spirits' and the coalition's among them,
    /// alone and stacked four deep, filled and unfilled, in looks of colour, of black and white, of the
    /// dark, and of outlines alone.
    #[test]
    #[ignore]
    fn gallery_colours() {
        let mut html = String::from("<body style='margin:8px;background:#777;display:flex;flex-wrap:wrap;gap:10px;align-items:center'>");
        let fantasy = ["dwarf", "goblin", "giant", "spirit", "coalition", "undead"].map(|f| vec![("folk", f), ("icon", "foot"), ("mod1", "shields"), ("mod2", "veteran")]);
        let grim = [vec![("folk", "guard")], vec![("folk", "astartes")], vec![("folk", "mechanicus")], vec![("style", "app6"), ("standing", "hostile")], vec![("style", "app6"), ("standing", "unknown")], vec![("style", "app6"), ("standing", "neutral")]]
            .map(|f| [&f[..], &[("mode", "40k"), ("icon", "mechinf"), ("mod1", "vox"), ("mod2", "veteran")]].concat());
        let frames: Vec<Vec<(&str, &str)>> = fantasy.into_iter().chain(grim).collect();
        // every livery, on every frame of the spread: alone and filled, then stacked and unfilled
        for (id, label) in [("", "None")].iter().chain(LIVERIES) {
            html += &head(&format!("Livery: {label}"));
            for f in &frames {
                html += &tile(&[&f[..], &[("livery", id), ("colour2", "#e0b83c")]].concat());
                html += &tile(&[&f[..], &[("livery", id), ("colour2", "#e0b83c"), ("stack", "4"), ("fill", "none")]].concat());
            }
        }
        // every rim with every hatching, the icon and its marks in a colour of their own, on a dark custom field
        for rim in ["", "heavy", "double"] {
            for (hatch, label) in [("", "None")].iter().chain(HATCHES) {
                html += &head(&format!("Rim: {}; hatching: {label}; a charge in its own colour on a custom field, stacked and expected", if rim.is_empty() { "plain" } else { rim }));
                for f in &frames {
                    let more = [("rim", rim), ("hatch", hatch), ("charge", "custom"), ("chargecolour", "#f4ecd8"), ("fill", "custom"), ("colour", "#2a3f7e")];
                    html += &tile(&[&f[..], &more].concat());
                    html += &tile(&[&f[..], &more, &[("stack", "4"), ("status", "expected"), ("livery", "chief"), ("command", "1")]].concat());
                }
            }
        }
        // a few looks of each mode, an outline look among them, its custom colour now the mark's ink
        let looks = [("", "plain"), ("", "mono"), ("", "ranger"), ("", "forge"), ("40k", "app6mono"), ("40k", "overlay"), ("40k", "night"), ("40k", "krieg")];
        for (mode, style) in looks {
            html += &head(&format!("Look: {style}"));
            for (fill, livery, hatch, rim) in [("custom", "quarterly", "", "double"), ("", "bend", "diagonal", "heavy"), ("none", "perpale", "crossed", ""), ("dark", "pale", "upright", "double"), ("custom", "", "", "")] {
                for f in frames.iter().filter(|f| f.iter().any(|p| p.0 == "mode") == (mode == "40k")).take(3) {
                    let more = [("style", style), ("fill", fill), ("colour", "#c9a227"), ("livery", livery), ("colour2", "#1f4f2a"), ("hatch", hatch), ("rim", rim), ("charge", "custom"), ("chargecolour", "#7a1f1f")];
                    // a look's own entry wins over the frame's style, so the NATO frames are drawn in it too
                    let pairs: Vec<(&str, &str)> = f.iter().copied().filter(|p| p.0 != "style").chain(more).collect();
                    html += &tile(&pairs);
                }
            }
        }
        std::fs::write("target/own-colours.html", html).unwrap();
    }

    /// A unit's fields are read as `URLSearchParams` reads them, broken ones too: nothing written in a link is lost.
    #[test]
    fn fields_are_read_as_a_browser_reads_them() {
        let read = fields("name=D%C3%BBrin+%26+Sons&notes=1%2B1=2&&labels&=x&count=%ZZ%+1%E9%&name=B");
        let read: Vec<_> = read.iter().map(|f| (f.0.as_str(), f.1.as_str())).collect();
        assert_eq!(read, [("name", "D\u{fb}rin & Sons"), ("notes", "1+1=2"), ("labels", ""), ("", "x"), ("count", "%ZZ% 1\u{fffd}%"), ("name", "B")]);
    }

    /// Pictures leave the address for the browser's storage and come back from it, and nothing a
    /// stranger's link or a spoilt store holds comes back as anything but itself.
    #[test]
    fn pictures_are_stowed_and_found() {
        use std::cell::RefCell;
        let pic = "data:image/webp;base64,UklGRh4AAABXRUJQVlA4TBEAAAAvAAAAAAfQ//73v/+BiOh/AAA=";
        // as the form writes it: every letter but the safe ones escaped
        let enc: String = pic.bytes().map(|b| if b.is_ascii_alphanumeric() { char::from(b).to_string() } else { format!("%{b:02X}") }).collect();
        let link = format!("mode=&title={enc}&name=A+b%26c&emblem={enc}&sub=1&badge={enc}&image={enc}&notes={enc}&crestown=data%3Atext&wargear=data%3Aimage%2Fpng%3Bbase64%2C%ZZ%+1%E9%&sub=1&count=%ZZ%+1%");
        let store = RefCell::new(HashMap::new());
        let stowed = stow(&link, &mut |hex, p| {
            store.borrow_mut().insert(hex.to_string(), p.to_string());
            true
        });
        assert_eq!(store.borrow().len(), 1, "one picture kept once, however many units wear it");
        let hex = store.borrow().keys().next().unwrap().clone();
        // only the fields that wear a picture give theirs up: one in the title or the notes stays where it is
        assert_eq!(stowed, format!("mode=&title={enc}&name=A+b%26c&emblem=picture%3A{hex}&sub=1&badge=picture%3A{hex}&image=picture%3A{hex}&notes={enc}&crestown=data%3Atext&wargear=data%3Aimage%2Fpng%3Bbase64%2C%ZZ%+1%E9%&sub=1&count=%ZZ%+1%"));
        assert_eq!(unstow(&stowed, &|h| store.borrow().get(h).cloned()), link, "found again, byte for byte");
        // nowhere to keep it: the picture stays in the link
        let mut asked = 0;
        let mut refuse = |_: &str, _: &str| {
            asked += 1;
            false
        };
        assert_eq!(stow(&link, &mut refuse), link);
        assert_eq!(asked, 1, "one picture is looked up once, however many units wear it");
        // a link without pictures, or with nothing kept, passes untouched
        let plain = "mode=40k&style=night&title=%3Cscript%3E&sub=2&picture=1&=&&x&emblem=&badge&crestown=M0,0+L4,4";
        assert_eq!(stow(plain, &mut |_, _| panic!("no picture here")), plain);
        assert_eq!(unstow(plain, &|_| panic!("no reference here")), plain);
        // a reference not found, not of 16 hex digits, or found to be no picture or another one, stays
        let refs = format!("emblem=picture%3A{hex}&badge=picture:{hex}&crestown=picture%3A{}&emblem=picture%3AZZ&badge=picture%3A{}", hex.to_uppercase(), "0".repeat(17));
        assert_eq!(unstow(&refs, &|_| None), refs);
        for spoilt in ["<script>alert(1)</script>", "data:image/png;base64,AAAA\"><x", "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB"] {
            assert_eq!(unstow(&refs, &|_| Some(spoilt.into())), refs, "{spoilt}");
        }
        // the unescaped spelling of a reference is found as well
        assert!(unstow(&format!("badge=picture:{hex}"), &|h| store.borrow().get(h).cloned()).ends_with(&enc));
        // and a reference in a field that wears no picture is left a reference
        let notes = format!("notes=picture%3A{hex}&name=picture:{hex}");
        assert_eq!(unstow(&notes, &|h| store.borrow().get(h).cloned()), notes);
    }

    /// `cargo test gallery -- --ignored` also writes target/own-words.html: slot text, an echelon written
    /// out, the motto and the deeds on a spread of frames of both modes, alone and stacked four deep, with
    /// and without the pole and the arrow, in each lettering; long labels on two lines; and a chart of each
    /// mode whose own names for its echelons its key and its title use.
    #[test]
    #[ignore]
    fn gallery_words() {
        let mut html = String::from("<body style='margin:8px;background:#777;display:flex;flex-wrap:wrap;gap:10px;align-items:center'>");
        let fantasy = ["dwarf", "goblin", "giant", "spirit", "coalition", "undead"].map(|f| vec![("folk", f), ("icon", "foot")]);
        let grim = [vec![("folk", "guard")], vec![("folk", "astartes")], vec![("style", "app6"), ("standing", "hostile")], vec![("style", "app6"), ("standing", "neutral")]].map(|f| [&f[..], &[("mode", "40k"), ("icon", "infantry")]].concat());
        let frames: Vec<Vec<(&str, &str)>> = fantasy.into_iter().chain(grim).collect();
        let words = [("tag1", "IX"), ("tag2", "3"), ("sizetext", "CLAN"), ("labels", "1"), ("name", "Ironguard"), ("commander", "Thane Borri"), ("notes", "Oath-sworn"), ("throng", "3rd Throng"), ("motto", "Stone remembers"), ("deeds", "Hollow Pass, the Black Ford")];
        for (stack, command, direction) in [("1", "", ""), ("1", "1", "270"), ("4", "", "135"), ("4", "1", "315")] {
            html += &head(&format!("Slot text, an echelon written out, the motto and the deeds: stack {stack}, pole {command:?}, arrow {direction:?}"));
            for f in &frames {
                html += &tile(&[&f[..], &words, &[("stack", stack), ("command", command), ("direction", direction), ("charge", "custom"), ("chargecolour", "#7a1f1f")]].concat());
            }
        }
        for hand in ["military", "stonecraft", "imperial", "grenze", "norse"] {
            html += &head(&format!("Its own lettering: {hand}, an arms mark above in place of the slot's text, and a long echelon fitted to the frame"));
            for f in &frames {
                let arms = if f.contains(&("mode", "40k")) { "vox" } else { "shields" };
                html += &tile(&[&f[..], &words, &[("hand", hand), ("mod1", arms), ("sizetext", "WWWWWW"), ("warband", "1")]].concat());
            }
        }
        html += &head("Long labels on two lines: every label small, the motto and the deeds too, a short one on one line, a long one on two; with the pole and an arrow pointing west; then short ones alone, wrapped; then the long ones unwrapped");
        let long = [("name", "Ironguard of the Eastern Gate"), ("wargear", "Great axes and crossbows"), ("location", "Under the Hollow Pass"), ("sighted", "Three nights past"), ("commander", "Thane Borri Stonefist"), ("notes", "Oath-sworn to the High King"), ("throng", "3rd Throng of the Hold"), ("count", "1,250")];
        let mixed = [("notes", "Oath-sworn"), ("location", "East gate"), ("motto", "Stone remembers what the hills forget"), ("deeds", "Hollow Pass, the Black Ford, Karak Varn")];
        for f in &frames {
            html += &tile(&[&f[..], &words, &long, &mixed, &[("wrap", "1"), ("command", "1"), ("direction", "270")]].concat());
        }
        for f in frames.iter().take(3) {
            html += &tile(&[&f[..], &words, &[("wrap", "1")]].concat());
        }
        for f in frames.iter().take(2) {
            html += &tile(&[&f[..], &words, &long].concat());
        }
        html += &head("Individuals in their units: in a plain unit; in one with every label and the badge, stacked; wrapped; with the pole, an arrow and units under it, in several commands");
        for look in ["folk=dwarf&icon=foot&fill=light", "mode=40k&style=munitorum&folk=guard&icon=infantry", "mode=40k&style=app6&folk=guard&icon=infantry"] {
            let hero = "size=&icon=hero&relation=embedded&labels=1&name=Sgt Kell&stack=1&badge=&command=&direction=&commander=&throng=&motto=&deeds=&count=";
            let busy = format!("size=company&stack=3&labels=1&name=Ironguard&commander=Thane Borri&notes=Oath-sworn&throng=3rd Throng&motto=Stone remembers&deeds=Hollow Pass&badge={BADGE}");
            let two = [format!("{hero}&notes=Hero of the Eastern Gate&wargear=Thunder axe"), format!("{hero}&name=Old Brokk&fill=dark&size=lone&throng=Hearthguard&motto=Not one step&deeds=The Black Ford")];
            let unit = "size=company&labels=1&name=Ironguard";
            let march = "size=regiment&labels=1&name=2nd Regiment&command=1&direction=90&adjust=both";
            for (more, tree) in [("", vec![(0, unit), (1, hero)]), ("", vec![(0, &busy), (1, &two[0]), (1, &two[1])]), ("wrap=1&", vec![(0, &busy), (1, &two[0]), (1, &two[1])]), ("legend=1&", vec![(0, march), (1, &two[0]), (1, unit), (1, unit), (0, march), (1, unit), (2, unit), (2, &two[1]), (0, unit)])] {
                html += &grim_chart(&format!("{more}{look}&scale=50"), &tree).3;
            }
        }
        html += &head("The displays that show less: names and strengths only, and all but the notes");
        for display in ["names", "nonotes"] {
            for f in frames.iter().take(3) {
                html += &tile(&[&f[..], &words, &long, &[("display", display)]].concat());
            }
        }
        html += &head("A chart whose own names for its echelons its key uses");
        html += &grim_chart("title=The Throng of Duragrim&sizenames=army=Great throng, regiment=Hearth, company=Clan, band=Kin-band, battle=Wing&scale=40&legend=1", &THRONG).3;
        html += &head("And one of the 40k mode");
        html += &grim_chart("mode=40k&title=Taros Campaign&sizenames=army=Host, regiment=Chapter, company=Company, squad=Kill team, division=Crusade&scale=40&legend=1", &ARMY).3;
        std::fs::write("target/own-words.html", html).unwrap();
    }

    /// A picture of the page's own making, 24 by 16, wider than tall: a red shield with a gold cross.
    const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAABgAAAAQCAYAAAAMJL+VAAAAo0lEQVR42mNgoDFghDEe7LD5T02DFTyOMDIwMDCwIAvuS75NFcOd5qrC2UzkaEY2gBBgonUc0NwCFmLDkpAcrvgbWB9gcxXM5cSmOBbkdAvLC5QkV6e5qvA8gOEDmMSDHTb/SbUE5jNkw3EGEam+QXc1UZGs4HGEUcHjCCOhTIXPcJSyCB/AFmS4goRs8GCHzf8HO2z+z5MW/0/tghHDIlI0AAD5yEReGeS6XQAAAABJRU5ErkJggg==";

    /// A unit's own device takes the icon's place in its box and in its charge's colour, unless an
    /// inscription is there; what draws nothing leaves the icon; a picture is one image in the box the
    /// device would fill, and the picture grows to take it in; the mirror turns the icon and the device;
    /// honours stand over the size marks; and with none of it the mark is as it was.
    #[test]
    fn devices_are_worn() {
        let dwarf = [("folk", "dwarf"), ("icon", "foot")];
        let worn = |more: &[(&str, &str)]| mark(&[&dwarf[..], more].concat());
        let device = "M0,0 L30,0 L30,20 Z M0,10 L10,20";
        // in place of the icon, as if there were none (its title still names the icon: the key's lane names it), and
        // an inscription in place of both
        let drawing = |svg: String| svg.split("</title>").nth(1).unwrap().to_string();
        assert_eq!(drawing(worn(&[("emblem", device)])), drawing(mark(&[("folk", "dwarf"), ("emblem", device)])));
        assert_ne!(worn(&[("emblem", device)]), worn(&[]));
        assert_eq!(worn(&[("emblem", device), ("inscription", "IRON")]), worn(&[("inscription", "IRON")]));
        // in the box of the icon, 72 by 48 round (100, 100), its strokes kept inside it
        let svg = worn(&[("emblem", device), ("charge", "custom"), ("chargecolour", "#123456")]);
        let drawn: Vec<_> = paths(&svg).into_iter().filter(|p| p.0.contains("#123456")).collect();
        assert_eq!(drawn.len(), 2, "a solid and a stroke: {svg}");
        let r = |a: &str| a.split("stroke-width=\"").nth(1).map_or(0.0, |w| w.split('"').next().unwrap().parse::<f64>().unwrap() / 2.0);
        for (attrs, subs) in &drawn {
            for &(x, y) in subs.iter().flat_map(|s| &s.0) {
                assert!((x - 100.0).abs() + r(attrs) <= 36.01 && (y - 100.0).abs() + r(attrs) <= 24.01, "({x}, {y}) is outside the icon's box");
            }
        }
        // what is no device leaves the icon: nothing readable, a picture that is none, a reference never found
        for nothing in ["", "Z", "M5,5", "<script>", "data:image/svg+xml;base64,PHN2Zz4=", "picture:0123456789abcdef"] {
            assert_eq!(worn(&[("emblem", nothing)]), worn(&[]), "{nothing}");
            assert_eq!(worn(&[("badge", nothing)]), worn(&[]), "{nothing}");
        }
        // a picture: one image in the icon's box, or in the badge's, the picture grown to take it in
        let svg = worn(&[("emblem", PNG)]);
        check(&svg);
        assert!(svg.contains(&format!("<image href=\"{PNG}\" x=\"64\" y=\"76\" width=\"72\" height=\"48\" preserveAspectRatio=\"xMidYMid meet\"/>")), "{svg:.300}");
        let svg = worn(&[("badge", PNG)]);
        let (vb, [x, y, w, h]) = (check(&svg), placed(&svg));
        assert!(vb[0] + vb[2] >= x + w + 4.0 && vb[1] + vb[3] >= y + h + 4.0, "{vb:?}");
        // the badge takes the two rows straight under the last drawn on the right, or under the (+) row beside the
        // frame's middle where none is: the rows of the dwarf's frame are 28 apart, the (+) row's at 58
        let top = |more: &[(&str, &str)]| placed(&worn(&[&[("badge", PNG), ("adjust", "both")], more].concat()))[1];
        let all = [("labels", "1"), ("commander", "Borri"), ("notes", "Sworn"), ("throng", "3rd"), ("motto", "Stone"), ("deeds", "Hollow Pass")];
        assert_eq!(top(&[]), 76.0);
        assert_eq!(top(&all[1..]), 76.0, "the labels are off");
        assert_eq!(top(&all[..2]), 104.0);
        assert_eq!(top(&[all[0], all[3]]), 160.0, "under the throng, the rows above it empty");
        assert_eq!(top(&all), 216.0);
        assert_eq!(top(&[&all[..], &[("display", "names")]].concat()), 76.0, "a display that hides them all");
        assert_eq!(top(&[&all[..], &[("display", "nonotes"), ("deeds", ""), ("motto", ""), ("throng", "")]].concat()), 104.0);
        // turned: every point of the icon and of the device as it would stand across the middle of the frame
        for more in [vec![], vec![("emblem", device)]] {
            let (plain, turned) = (worn(&more), worn(&[&more[..], &[("mirror", "1")]].concat()));
            let (plain, turned) = (paths(&plain), paths(&turned));
            let changed: Vec<_> = turned.iter().filter(|p| !plain.contains(p)).collect();
            assert!(!changed.is_empty() && changed.len() == plain.iter().filter(|p| !turned.contains(p)).count());
            for (attrs, subs) in changed {
                let pts: Vec<_> = subs.iter().flat_map(|s| s.0.iter().map(|p| (round(200.0 - p.0), p.1))).collect();
                assert!(plain.iter().any(|p| &p.0 == attrs && p.1.iter().flat_map(|s| &s.0).copied().collect::<Vec<_>>() == pts), "{more:?}: {attrs}");
            }
        }
        // honours: as many as asked, ten at most, over the size marks, and none for what is no number
        let army = [("size", "army")];
        let count = |n: &str| paths(&worn(&[&army[..], &[("pips", n)]].concat())).len() - paths(&worn(&army)).len();
        assert_eq!(["0", "3", "10", "11", "-2", "NaN", "1e999", "three"].map(count), [0, 3, 10, 10, 0, 0, 0, 0]);
        let svg = worn(&[&army[..], &[("pips", "3"), ("pip", "rune")]].concat());
        let all = paths(&svg);
        let low = |p: &Path| p.1.iter().flat_map(|s| &s.0).fold(f64::MIN, |m, q| m.max(q.1));
        let high = |p: &Path| p.1.iter().flat_map(|s| &s.0).fold(f64::MAX, |m, q| m.min(q.1));
        let crosses = &all[all.len() - 5..all.len() - 3];
        assert!(all[all.len() - 3..].iter().all(|p| crosses.iter().all(|x| low(p) < high(x))), "{svg}");
        // the chart's own crest, a device or a picture, where its crest is your own
        for (crestown, more) in [(device, "<path"), (PNG, "<image")] {
            let look = format!("crest=own&crestown={crestown}");
            let (with, without) = (grim_chart(&look, &THRONG).0, grim_chart("crest=own", &THRONG).0);
            assert_eq!(with.matches(more).count(), without.matches(more).count() + if more == "<path" { 2 } else { 1 });
        }
    }

    /// The image of a unit stands over all else that is drawn of it, as large as its place allows and in the picture's own
    /// shape, which the start of a file of each kind gives; and units that differ in it are not drawn as one.
    #[test]
    fn an_image_stands_over_its_unit() {
        let files = [
            ("png;base64,iVBORw0KGgoAAAANSUhEUgAAASwAAAIB", (300.0, 513.0)),
            ("jpeg;base64,/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAgGBgcGBQgHBwcJCQgKDBQNDAsLDBkSEw8UHRofHh0aHBwgJC4nICIsIxwcKDcpLDAxNDQ0Hyc5PTgyPC4zNDL/2wBDAQkJCQwLDBgNDRgyIRwhMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjL/wAARCAIBASw=", (300.0, 513.0)),
            ("webp;base64,UklGRhAbAABXRUJQVlA4IAQbAABQ7wKdASq8AogT", (700.0, 5000.0)),
            ("webp;base64,UklGRrgAAABXRUJQVlA4TKsAAAAvu8LhBAdQjyIX", (700.0, 5000.0)),
            ("webp;base64,UklGRs4bAABXRUJQVlA4WAoAAAAQAAAAuwIAhxMA", (700.0, 5000.0)),
        ];
        for (file, size) in files {
            let whole = format!("data:image/{file}");
            assert_eq!(pixels(&whole), Some(size), "{file}");
            // cut short, or with no size in it, it has none
            assert!((0..whole.len() - 6).all(|n| pixels(&whole[..n]).is_none()), "{file}");
        }
        assert_eq!(["iVBORw0KGgoAAAANSUhEUgAAAAAAAAAA", "/9j/AAA/", "////////////////////////////////"].map(|file| pixels(&format!("data:image/png;base64,{file}"))), [None; 3]);

        let busy = [("size", "army"), ("pips", "3"), ("warband", "1"), ("feint", "1"), ("labels", "1"), ("count", "900"), ("command", "1"), ("name", "Ironguard")];
        for frame in FANTASY.frames.iter().map(|f| (f.id, "")).chain(GRIM.frames.iter().map(|f| (f.id, "40k"))) {
            for more in [&[][..], &busy] {
                let unit = [&[("folk", frame.0), ("mode", frame.1)], more].concat();
                let (bare, svg) = (mark(&unit), mark(&[&unit[..], &[("image", PNG)]].concat()));
                let ([x, y, w, h], vb) = (placed(&svg), check(&svg));
                // all else is drawn as it was, under the image
                assert_eq!(svg.matches("<path").count(), bare.matches("<path").count());
                assert!(paths(&svg).iter().zip(paths(&bare)).all(|(a, b)| *a == b), "{unit:?}");
                assert!((x + w / 2.0 - 100.0).abs() < 0.02 && (w, h) == (150.0, 100.0) && (y + h + 9.0 - viewbox(&bare)[1] - 4.0).abs() < 0.03, "{unit:?}: {x} {y} {w} {h}");
                assert!(vb[0] <= x - 4.0 + 0.01 && (vb[1] - y + 4.0).abs() < 0.02 && vb[0] + vb[2] >= x + w + 4.0 - 0.01, "{unit:?}: {vb:?}");
            }
        }
        // a tall one is held to its height, and a square one to its width
        assert_eq!(placed(&mark(&[("image", &format!("data:image/{}", files[0].0))]))[2..], [116.96, 200.0]);
        assert_eq!(placed(&mark(&[("image", "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAAB")]))[2..], [150.0, 150.0]);

        // stacked, three alike are one symbol, but not with one that has an image
        let chart = |third: &str| {
            let tree = [(0, "stacksubs=1"), (1, "name=1"), (1, "name=2"), (1, third)];
            list("", &tree, |units| arrange(units, |units, _| units.len()))
        };
        assert_eq!((chart("name=3"), chart(&format!("name=3&image={PNG}"))), (2, 3));
    }

    /// An image that replaces the symbol is all that is drawn of a unit, whatever its fields say, and what goes by the frame
    /// goes by the image: the lines, the individuals, and the copies behind it. The unit keeps its words, and what is not
    /// drawn is neither in the key nor an issue. A tick without an image replaces nothing.
    #[test]
    fn an_image_replaces_the_symbol() {
        let (drawing, alone) = (|svg: &str| svg.split_once("</title>").unwrap().1.trim_end_matches("</svg>").to_string(), [("image", PNG), ("imageonly", "1")]);
        let (image, title) = (drawing(&mark(&alone)), |svg: &str| svg.split("title>").nth(1).unwrap().to_string());
        assert_eq!((image.matches('<').count(), placed(&image), viewbox(&mark(&alone))), (1, [25.0, 50.0, 150.0, 100.0], [21.0, 46.0, 158.0, 108.0]));
        let marks = [("labels", "1"), ("count", "900"), ("size", "army"), ("inscription", "IRON"), ("tag1", "IX"), ("tag2", "3"), ("sizetext", "CLAN"), ("emblem", BADGE), ("badge", BADGE), ("pips", "3"), ("command", "1"), ("warband", "1"), ("feint", "1"), ("direction", "135"), ("fill", "custom"), ("colour", "#2a3f7e"), ("wrap", "1")];
        let busy: Vec<(&str, &str)> = LABELS.iter().map(|l| (*l, "Old Brokk")).chain(marks).collect();
        for mode in ["", "40k"] {
            for (name, items) in choices(mode) {
                for (id, _) in items {
                    let unit = [&busy[..], &[("mode", mode), (name, id)]].concat();
                    let (symbol, svg) = (mark(&unit), mark(&[&unit[..], &alone].concat()));
                    assert!(drawing(&svg) == image && title(&svg) == title(&symbol), "{mode} {name} {id}");
                }
            }
            for lost in ["", "picture:0123456789abcdef", BADGE] {
                let unit = [&busy[..], &[("mode", mode)]].concat();
                assert_eq!(mark(&[&unit[..], &[("image", lost), ("imageonly", "1")]].concat()), mark(&unit), "{lost}");
            }
        }

        // of the copies behind it the edges show, each from the edge of the one before it, in the theme's colours
        let three = mark(&[&alone[..], &[("stack", "3"), ("mode", "40k"), ("style", "dataslate"), ("scale", "200")]].concat());
        assert!(three.contains("width=\"352\"") && three.matches("fill=\"#061309\" stroke=\"#6dff9a\"").count() == 2);
        let sheet = |at: f64| vec![(166.0 + at, 50.0 + at), (175.0 + at, 50.0 + at), (175.0 + at, 150.0 + at), (25.0 + at, 150.0 + at), (25.0 + at, 141.0 + at)];
        assert_eq!(paths(&three).into_iter().map(|p| p.1[0].0.clone()).collect::<Vec<_>>(), [sheet(18.0), sheet(9.0)]);
        assert!(three.ends_with(&format!("{image}</svg>")) && viewbox(&three) == [21.0, 46.0, 176.0, 126.0]);

        // a line to a unit under it starts at its foot, and one to an individual there too, and ends at the side of the image
        // of an individual, which has no labels either
        let tall = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAASwAAAIB";
        let tree = [(0, format!("image={tall}&imageonly=1&labels=1&name=Ironguard&folk=highelf")), (1, "icon=foot".into()), (1, format!("image={PNG}&imageonly=1&stack=2"))];
        let (svg, _, boxes, _) = grim_chart("", &tree.each_ref().map(|u| (u.0, u.1.as_str())));
        let spots = stand_clear(&tree, &svg, &boxes);
        assert!(paths(&svg)[0].1.iter().all(|line| line.0[0].1 == spots[0].1 + 200.0));
        let hero = [("icon", "hero"), ("labels", "1"), ("name", "Old Brokk"), ("folk", "undead")];
        let read = |pairs: Vec<(&'static str, &'static str)>| move |k: &str| pairs.iter().rfind(|p| p.0 == k).map_or(String::new(), |p| p.1.to_string());
        let (svg, boxes, _) = carry(&read([&hero[..], &alone].concat()), &[&read(hero.to_vec()), &read([&hero[..], &[("image", tall), ("imageonly", "1")]].concat())]);
        let lines: Vec<Vec<(f64, f64)>> = paths(&svg).into_iter().filter(|p| p.0.contains("\"10 6\"")).map(|p| p.1[0].0.clone()).collect();
        assert!(lines.len() == 2 && lines.iter().all(|line| line[0] == (168.0, 150.0)), "{lines:?}");
        let ([left, top, _, high], end) = (boxes[1], lines[1][2]);
        assert!(high == 104.0 && (end.0 - left - 2.0).abs() < 0.02 && (end.1 - top - 52.0).abs() < 0.02, "{boxes:?} {end:?}");
        assert!(!svg.rsplit("<image ").next().unwrap().contains("<path"));

        // the key names what is drawn, and there is none where only images are
        let replaced = format!("folk=elf&standing=foe&hatch=crossed&fill=custom&colourname=Clan&icon=lord&badge={BADGE}&status=destroyed&adjust=both&motto=A&labels=1&count=9&colour=#2a3f7e&image={PNG}&imageonly=1");
        let words = |tree: &[(usize, &str)]| keyed("", tree).0.into_iter().map(|i| i.3).collect::<Vec<_>>();
        assert_eq!(words(&[(0, &replaced), (1, "folk=dwarf&icon=foot&standing=neutral")]), ["Dwarf", "Infantry", ORGANIC]);
        assert_eq!((words(&[(0, &replaced)]), words(&[(0, &replaced), (1, &format!("{replaced}&stack=2&relation=attached"))])), (vec![], vec![MARKS[3].to_string(), RELATIONS[0].1.into()]));
        assert_eq!(words(&[(0, &replaced), (1, &format!("{replaced}&relation=embedded&units=2"))]), [ORGANIC]);
        assert_eq!(grim_chart("legend=1", &[(0, &replaced)]), grim_chart("", &[(0, &replaced)]));
        // but the strength of a formation is listed, though its units are hidden, and the word in it explained
        assert_eq!(words(&[(0, &format!("{replaced}&hqcount=12")), (1, &replaced)]), [ORGANIC, MARKS[5]]);
        let folded = |look: &str| list(look, &[(0, format!("{replaced}&collapsed=1").as_str()), (1, "standing=foe&count=100")], |units| arrange(units, |units, _| chart(units).0.len()));
        assert!(folded("legend=1") > folded(""));
        // a sample has the frame of a symbol that is drawn, or the unit's own if none is
        let (drawn, two) = ("folk=goblin&stack=2&labels=1&motto=Iron", format!("{replaced}&stack=2"));
        let samples = |tree: &[(usize, &str)]| keyed("", tree).0.into_iter().filter(|i| [MARKS[3], READING].contains(&&*i.3)).map(|i| i.0).collect::<Vec<_>>();
        assert_eq!(samples(&[(0, &two), (1, drawn)]), samples(&[(0, drawn)]));
        assert_eq!(samples(&[(0, &two)]), samples(&[(0, &two.replace("&imageonly=1", "").replace("motto=A", ""))]));
        // nor is what cannot be seen an issue
        let issues = |more: &str| keyed("", &[(0, "folk=elf&icon=lord&wargear=axes"), (1, &format!("folk=elf&icon=lord&wargear=axes&mod1=shields&fill=custom&colour=#2a3f7e&image={PNG}{more}"))]).1.len();
        assert_eq!((issues(""), issues("&imageonly=1")), (2, 0));

        // alike in what is drawn, they are one symbol
        let alike = |other: &str| list("", &[(0, "stacksubs=1"), (1, &format!("name=1&image={PNG}&imageonly=1")), (1, &format!("name=2&command=1&image={other}&imageonly=1"))], |units| arrange(units, |units, _| units.len()));
        assert_eq!((alike(PNG), alike(tall)), (2, 3));
    }

    /// `cargo test gallery -- --ignored` also writes target/own-heraldry.html: devices as the icon, solid,
    /// in strokes, both, thin and turned, on frames of both modes; the badge in each place it takes, on all 45
    /// frames, alone and stacked, with the pole and the arrow, labels on and off; honours of each kind and count; the chart's
    /// own crest in a chart of each mode; and a picture in each place a device can stand.
    #[test]
    #[ignore]
    fn gallery_heraldry() {
        let mut html = String::from("<body style='margin:8px;background:#777;display:flex;flex-wrap:wrap;gap:10px;align-items:center'>");
        let fantasy = ["dwarf", "goblin", "giant", "spirit", "coalition", "undead"].map(|f| vec![("folk", f)]);
        let grim = [vec![("folk", "guard")], vec![("folk", "astartes")], vec![("style", "app6"), ("standing", "hostile")], vec![("style", "app6"), ("standing", "neutral")]].map(|f| [&f[..], &[("mode", "40k")]].concat());
        let spread: Vec<Vec<(&str, &str)>> = fantasy.into_iter().chain(grim).collect();
        let shield = "M0,0 L40,0 L40,26 L20,44 L0,26 Z M8,6 L32,6 L32,24 L20,34 L8,24 Z";
        let devices = [
            ("solid: a shield with a hole cut in it", shield),
            ("strokes: crossed hammers", "M0,0 L40,30 M40,0 L0,30 M-4,4 L4,-4 M36,-4 L44,4"),
            ("both: a tower and its flag", "M10,40 L10,10 L30,10 L30,40 Z M20,10 L20,0 L32,4 L20,8"),
            ("thin: one line across", "M0,0 L100,4"),
            ("facing right: a wing", "M0,20 L30,0 L40,4 L22,14 L44,10 L26,24 L40,24 L10,32 Z"),
        ];
        for (words, d) in devices {
            html += &head(&format!("Its own icon, {words}; in the charge's colour; and turned"));
            for f in &spread {
                html += &tile(&[&f[..], &[("emblem", d), ("mod1", "shields"), ("size", "company")]].concat());
            }
            for f in spread.iter().take(2) {
                html += &tile(&[&f[..], &[("emblem", d), ("charge", "custom"), ("chargecolour", "#e0b83c"), ("fill", "dark")]].concat());
                html += &tile(&[&f[..], &[("emblem", d), ("mirror", "1")]].concat());
            }
        }
        html += &head("The icons of the tables turned to face the other way, beside themselves");
        for icon in ["cavalry", "beasts", "lord", "monster"] {
            html += &tile(&[("icon", icon)]);
            html += &tile(&[("icon", icon), ("mirror", "1")]);
        }
        for icon in ["armour", "recon", "aquila"] {
            html += &tile(&[("mode", "40k"), ("icon", icon)]);
            html += &tile(&[("mode", "40k"), ("icon", icon), ("mirror", "1")]);
        }
        // the badge on every frame, in each place it takes
        let mut all: Vec<Vec<(&str, &str)>> = FRAMES.iter().map(|f| vec![("folk", f.id), ("icon", "foot")]).collect();
        all.extend(imperial::SERVICES.iter().map(|f| vec![("mode", "40k"), ("folk", f.id), ("icon", "infantry")]));
        all.extend(imperial::STANDINGS.iter().map(|s| vec![("mode", "40k"), ("style", "app6"), ("standing", s.0), ("icon", "infantry")]));
        let words = [("labels", "1"), ("name", "Ironguard"), ("commander", "Thane Borri"), ("throng", "3rd Throng"), ("motto", "Stone remembers"), ("deeds", "Hollow Pass")];
        let some = [("labels", "1"), ("name", "Ironguard"), ("commander", "Thane Borri"), ("adjust", "reinforced")];
        let places: [(&str, &[(&str, &str)]); 3] = [("nothing on the right: beside the frame's middle", &[]), ("under the commander, the last drawn", &some), ("under the deeds", &words)];
        for (place, labels) in places {
            for (stack, command, direction) in [("1", "", ""), ("1", "", "90"), ("4", "1", "90"), ("4", "1", "315")] {
                html += &head(&format!("The badge {place}: stack {stack}, pole {command:?}, arrow {direction:?}"));
                for f in &all {
                    let more = [("badge", shield), ("stack", stack), ("command", command), ("direction", direction), ("size", "regiment"), ("warband", if stack == "4" { "1" } else { "" })];
                    html += &tile(&[&f[..], &more, labels].concat());
                }
            }
        }
        html += &head("Honours of each kind, 1, 2, 3 and 10 of them, over a lone size mark, over others, with none, and under a bracket and a strength, on a spread of frames");
        for (mode, pip) in [("", "star"), ("", "rune"), ("", "notch"), ("40k", "star"), ("40k", "skull"), ("40k", "notch")] {
            let pip1 = if mode.is_empty() { "band" } else { "squad" };
            for (n, more) in [("1", vec![("size", "company")]), ("2", vec![("size", pip1)]), ("3", vec![("size", "army")]), ("1", vec![]), ("10", vec![("size", "alliance"), ("warband", "1"), ("labels", "1"), ("count", "1,250")])] {
                for f in spread.iter().filter(|f| f.contains(&("mode", "40k")) == (mode == "40k")).take(2) {
                    html += &tile(&[&f[..], &more, &[("pips", n), ("pip", pip), ("icon", if mode.is_empty() { "foot" } else { "infantry" })]].concat());
                }
            }
        }
        html += &head("A picture in each place a device can stand: as the icon, as the badge, and stacked with labels");
        for f in &spread {
            html += &tile(&[&f[..], &[("emblem", PNG), ("badge", PNG)]].concat());
        }
        for f in spread.iter().take(3) {
            html += &tile(&[&f[..], &[("emblem", PNG), ("badge", PNG), ("stack", "3")], &words[..]].concat());
        }
        html += &head("The chart's own crest: a device in each mode, then a picture in each");
        html += &grim_chart(&format!("crest=own&crestown={shield}&title=The Throng of Duragrim&scale=40"), &THRONG).3;
        html += &grim_chart(&format!("mode=40k&crest=own&crestown={}&title=Taros Campaign&scale=40", devices[4].1), &ARMY).3;
        html += &grim_chart(&format!("crest=own&crestown={PNG}&title=The Throng of Duragrim&scale=40"), &THRONG).3;
        html += &grim_chart(&format!("mode=40k&style=night&crest=own&crestown={PNG}&title=Taros Campaign&scale=40"), &ARMY).3;
        html += &head("A chart whose units wear their regiment's badge and their honours");
        let badged: Vec<(usize, String)> = THRONG.iter().map(|u| (u.0, format!("{}&badge={shield}&pips={}", u.1, u.0 + 1))).collect();
        let badged: Vec<(usize, &str)> = badged.iter().map(|u| (u.0, u.1.as_str())).collect();
        html += &grim_chart("title=The Throng of Duragrim&scale=40", &badged).3;
        std::fs::write("target/own-heraldry.html", html).unwrap();
    }

    /// A regiment whose mortar and anti-tank platoons are attached to its infantry. The deployment chart draws each under
    /// its host, one attached to another with it, marked with the company it is assigned to, and what each unit states
    /// follows: a host that is not broken down keeps its strength, a company with no platoon left is its HQ element.
    #[test]
    fn deployment_draws_attached_units_with_their_hosts() {
        // each unit as the view has it: its depth, designation, relation, (+) or (-), higher formation, strength and equipment
        let viewed = |view: &str, tree: &[(usize, &str)]| {
            let row = |u: &Unit| format!("{} {}", u.0, ["name", "relation", "adjust", "throng", "count", "wargear"].map(|k| u.1(k)).join("/"));
            list(view, tree, |units| deploy(units, |list, places| (list.iter().map(row).collect::<Vec<_>>(), places.to_vec(), tallies(list)[0].pers())))
        };
        let regiment = [
            (0, "name=61st Regiment&hqcount=40&count=323&wargear=12 Chimeras, 6 Mortars"),
            (1, "name=1st Infantry Company&hqcount=10"),
            (2, "name=1st Platoon&count=30"),
            (1, "name=2nd Infantry Company&hqcount=10"),
            (2, "name=1st Platoon&count=30"),
            (1, "name=3rd Infantry Company&count=120&wargear=12 Chimeras, Vox"),
            (1, "name=Mortar Company&hqcount=8&count=48&wargear=6 Mortars"),
            (2, "name=1st Mortar Platoon&count=20&wargear=3 Mortars&attachedto=1st platoon, 2nd infantry company"),
            (2, "name=2nd Mortar Platoon&count=20&wargear=3 Mortars&attachedto=3rd Infantry Company&throng=Corps Artillery"),
            (1, "name=Anti-tank Company&hqcount=5"),
            (2, "name=1st AT Platoon&count=15&attachedto=2nd Mortar Platoon"),
            (2, "name=2nd AT Platoon&count=15&attachedto=Anti-tank Company"),
        ];
        let (rows, places, total) = viewed("view=deployment", &regiment);
        let drawn = [
            "0 61st Regiment////323/12 Chimeras, 6 Mortars",
            "1 1st Infantry Company/////",
            "2 1st Platoon////30/",
            "1 2nd Infantry Company////60/",
            "2 1st Platoon////50/",
            "3 1st Mortar Platoon/attached//Mortar Company/20/3 Mortars",
            "1 3rd Infantry Company////155/12 Chimeras, Vox",
            "2 2nd Mortar Platoon/attached//Corps Artillery/35/3 Mortars",
            "3 1st AT Platoon/attached//Anti-tank Company/15/",
            "1 Mortar Company//reduced//8/",
            "1 Anti-tank Company//reduced//20/",
            "2 2nd AT Platoon////15/",
        ];
        assert_eq!(rows, drawn);
        assert_eq!((places, total.as_str()), (vec![0, 1, 2, 3, 4, 7, 5, 8, 10, 6, 9, 11], "323"));
        // the administrative chart is as it is kept, and lists nothing to check
        let (rows, places, total) = viewed("", &regiment);
        assert_eq!((rows[7].as_str(), places, total.as_str()), ("2 1st Mortar Platoon////20/3 Mortars", (0..12).collect(), "323"));
        assert_eq!(keyed("", &regiment).1, [""; 0]);
        // a designation that two units share is told apart by the parent unit's
        assert_eq!(list("", &regiment, calls)[2..5], ["1st Platoon, 1st Infantry Company", "2nd Infantry Company", "1st Platoon, 2nd Infantry Company"]);
        // the nearest of that name, so each of two regiments alike keeps to itself; a pair attached to each other moves
        // once; a unit that others were detached from stays reduced; and a unit with no strength leaves a total at least so many
        let order = |tree: &[(usize, &str)]| viewed("view=deployment", tree).1;
        let battalion = [(1, "name=Battalion"), (2, "name=A"), (2, "name=Mortars&attachedto=A")];
        assert_eq!(order(&[&[(0, "")], &battalion[..], &battalion[..]].concat()), [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(list("", &[&[(0, "")], &battalion[..], &battalion[..]].concat(), hosts), [None, None, None, Some(2), None, None, Some(5)]);
        assert_eq!(order(&[(0, ""), (1, "name=A&attachedto=B"), (1, "name=B&attachedto=A")]), [0, 2, 1]);
        let (rows, _, total) = viewed("view=deployment", &[(0, ""), (1, "name=A"), (1, "name=B&hqcount=5"), (2, "name=B1&count=9&relation=detached&attachedto=A")]);
        assert_eq!((rows[2].as_str(), rows[3].as_str(), total.as_str()), ("2 B1/attached//B/9/", "1 B//reduced///", "14+"));
        // a chart of two commands lends units from one to the other, a top unit too, with all that is under it, and a name
        // that both have is the nearer one; two top units that are attached to each other leave one on top
        let two = [(0, "name=Host of the Hold"), (1, "name=Ironguard&count=40"), (1, "name=Miners&attachedto=Ironguard"), (0, "name=Border Princes"), (1, "name=Ironguard&count=9"), (1, "name=Outriders&count=5&attachedto=Host of the Hold"), (0, "name=Rangers&count=8&attachedto=Border Princes")];
        let (rows, places, _) = viewed("view=deployment", &two);
        assert_eq!(places, [0, 1, 2, 5, 3, 4, 6]);
        assert_eq!(rows[3..], ["1 Outriders/attached//Border Princes/5/", "0 Border Princes//reduced//17/", "1 Ironguard////9/", "1 Rangers/attached///8/"]);
        assert_eq!(list("", &two, describe_chart), "Host of the Hold and 2 more: order of battle, 7 units");
        assert_eq!(order(&[(0, "name=A&attachedto=B"), (0, "name=B&attachedto=A")]), [1, 0]);
        // an individual is attached as a unit is, and is then in that unit; the one it leaves is not reduced, and none can be
        // attached to it; and a unit that says it is one, but has units under it, is none where those are drawn elsewhere
        let heroes = [(0, "name=HQ"), (1, "name=Kell&relation=embedded&attachedto=A"), (1, "name=A&count=9"), (1, "name=B&count=9&attachedto=Kell"), (1, "name=C&relation=embedded"), (2, "name=D&count=9&attachedto=B")];
        let (rows, places, total) = viewed("view=deployment", &heroes);
        assert_eq!((places, total.as_str()), (vec![0, 2, 1, 3, 5, 4], "27"));
        assert_eq!((rows[0].as_str(), rows[2].as_str(), rows[5].as_str()), ("0 HQ/////", "2 Kell/embedded//HQ//", "1 C//reduced///"));
        // a name no unit has, and a unit under it or the unit itself: it stays, and is listed to be checked
        for to in ["C", "A1", "A"] {
            let tree = [(0, "".to_string()), (1, format!("name=A&attachedto={to}")), (2, "name=A1".into()), (1, "name=B".into())];
            let tree: Vec<(usize, &str)> = tree.iter().map(|u| (u.0, u.1.as_str())).collect();
            assert_eq!((order(&tree), keyed("", &tree).1), (vec![0, 1, 2, 3], vec![format!("A: attached to {to}, but no unit it can be attached to has that designation.")]));
        }
        // of several as near as each other the first is meant, and that is listed too
        let twins = [(0, ""), (1, "name=1st Bn"), (2, "name=A"), (2, "name=A"), (1, "name=2nd Bn"), (2, "name=A"), (2, "name=B&attachedto=A"), (1, "name=C&attachedto=A")];
        assert_eq!(keyed("", &twins).1, ["C: attached to A, but 3 equally near units have that designation. The first one is used."]);
    }

    /// Hands `with` the units of `tree` (depth, fields), every unit with the chart-wide fields `look` as well.
    fn list<T, U: AsRef<str>>(look: &str, tree: &[(usize, U)], with: impl FnOnce(&[Unit]) -> T) -> T {
        let maps: Vec<HashMap<&str, &str>> = tree.iter().map(|u| look.split('&').chain(u.1.as_ref().split('&')).filter_map(|p| p.split_once('=')).collect()).collect();
        let gets: Vec<_> = maps.iter().map(|m| move |k: &str| m.get(k).copied().unwrap_or("").to_string()).collect();
        with(&tree.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect::<Vec<Unit>>())
    }

    /// A regiment of 199 units down to its squads, each battalion, company, platoon and squad like the next, stacks into
    /// five symbols, which name and count them all. Units that are not alike, or are not side by side, stay apart; a
    /// collapsed unit, or one on the chart's last level, holds all under it; and every total stays as it was.
    #[test]
    fn identical_units_stack_and_units_collapse() {
        let nth = |n: usize| format!("{n}{}", ["th", "st", "nd", "rd"].get(n).unwrap_or(&"th"));
        let mut regiment = vec![(0, "name=61st Regiment&size=regiment&hqcount=12".to_string())];
        for b in 1..=3 {
            regiment.push((1, format!("name={} Battalion&size=battalion&hqcount=20&hqkit=1 Chimera&commander=Major {b}", nth(b))));
            for c in 1..=5 {
                regiment.push((2, format!("name={} Company&size=company&hqcount=10&throng=61st&tag1={c}", nth(c))));
                for p in 1..=3 {
                    regiment.push((3, format!("name={} Platoon&size=platoon&hqcount=3", nth(p))));
                    regiment.extend((1..=3).map(|s| (4, format!("name={} Squad&size=squad&count=9&wargear=1 Chimera", nth(s)))));
                }
            }
        }
        // each symbol: its depth, designation, strength, stacked frames, and how many units it stands for; then the chart's totals
        let drawn = |look: &str, tree: &[(usize, String)]| {
            list(&format!("mode=40k&style=app6&folk=guard&icon=infantry&labels=1&{look}"), tree, |units| {
                arrange(units, |list, places| {
                    let (t, mut all) = (tallies(list), places.concat());
                    all.sort_unstable();
                    assert!(all.into_iter().eq(0..tree.len()), "each unit is stood for once: {places:?}");
                    let n: u64 = many(units).iter().enumerate().filter(|u| !embedded(units, u.0)).map(|u| u.1).sum();
                    assert!(describe_chart(list).ends_with(&format!(" {n} {}", if n == 1 { "unit" } else { "units" })), "{n}: {}", describe_chart(list));
                    let rows: Vec<String> = (0..list.len()).map(|i| format!("{} {}: {} [{}] {}", list[i].0, list[i].1("name"), shown(list, &t, i).0, list[i].1("stack"), places[i].len())).collect();
                    (rows, format!("{}, {}", t[0].pers(), listed(&t[0].kit, MAX_KINDS)))
                })
            })
        };
        let (rows, total) = drawn("", &regiment);
        assert_eq!((rows.len(), total.as_str()), (199, "1,572, 138 Chimera"));
        let stacked = [
            "0 61st Regiment: 1,572 [] 1",
            "1 1st–3rd Battalion: 3 × 520 PERS [3] 3",
            "2 1st–5th Company: 15 × 100 PERS [4] 15",
            "3 1st–3rd Platoon: 45 × 30 PERS [4] 45",
            "4 1st–3rd Squad: 135 × 9 PERS [4] 135",
        ];
        regiment[0].1 += "&stacksubs=1";
        assert_eq!(drawn("", &regiment), (stacked.map(String::from).to_vec(), total.clone()));
        // the symbol shows a label only where all its units have the same, a number inside the frame too, and the key's
        // table lists the headquarters of all of them
        list("mode=40k&style=app6&labels=1&legend=1", &regiment, |units| arrange(units, |list, _| {
            assert_eq!(["commander", "hqcount", "hqkit"].map(|k| list[1].1(k)), ["", "60", "3 Chimera"]);
            assert_eq!(["throng", "tag1"].map(|k| list[2].1(k)), ["61st", ""]);
            let (svg, [w, h], boxes) = chart(list);
            assert!(boxes.len() == 5 && w < 4512.0 && h < 2000.0 && !svg.contains("NaN"), "{w} by {h}");
            assert!([MARKS[3], MARKS[5]].iter().all(|m| legend(list, style(list[0].1)).0.iter().any(|i| i.3 == *m)));
        }));
        // a unit with none under it but one attached to it, drawn or not: the table lists what it holds itself as its HQ element
        let guard = [(0, "name=Guard&count=50&wargear=3 Chimeras"), (0, "name=Battalion"), (1, "name=Mortars&count=30&attachedto=Guard")];
        for look in ["", "&levels=1"] {
            let staff = list(&format!("view=deployment{look}"), &guard, |units| arrange(units, |list, _| ["hqcount", "hqkit"].map(|k| list[0].1(k))));
            assert_eq!(staff, ["50", "3 Chimeras"], "{look}");
        }
        // that is its strength and its equipment, which count ahead of what its HQ fields say
        let guard = [(0, "name=Guard&count=50&hqcount=5&wargear=3 Chimeras&hqkit=1 Leman Russ"), guard[1], guard[2]];
        let row = list("view=deployment", &guard, |units| arrange(units, |list, _| ["hqcount", "hqkit", "total", "totalkit"].map(|k| list[0].1(k))));
        assert_eq!(row, ["50", "3 Chimeras", "80", "3 Chimeras"]);
        // strengths may differ, and are added up
        let mut other = regiment.clone();
        other[1].1 = other[1].1.replace("hqcount=20", "hqcount=21");
        let (rows, _) = drawn("", &other);
        assert_eq!((rows.len(), rows[1].as_str()), (5, "1 1st–3rd Battalion: 3 units, 1,561 PERS [3] 3"));
        // other equipment sets a unit apart, and all it is under with it: the 1st and the 3rd Battalion are not side by side
        let mut other = regiment.clone();
        let squad = other.iter().rposition(|u| u.0 == 1).unwrap() - 1;
        other[squad].1 = other[squad].1.replace("1 Chimera", "2 Chimeras");
        let rows = drawn("", &other).0;
        let battalions: Vec<&String> = rows.iter().filter(|r| r.starts_with("1 ")).collect();
        assert_eq!(battalions, ["1 1st Battalion: 520 [] 1", "1 2nd Battalion: 520 [] 1", "1 3rd Battalion: 520 [] 1"]);
        assert!(rows.contains(&"2 1st–4th Company: 4 × 100 PERS [4] 4".into()) && rows.contains(&"4 3rd Squad: 9 [] 1".into()), "{rows:?}");
        // but not where the chart leaves equipment out
        assert_eq!(drawn("display=names", &other).0, stacked);
        // an individual in one unit sets it apart, with all it is under, and is shown with it on the last level or collapsed; one
        // listed between two units does not
        let hero = |depth: usize| (depth, "name=Sgt Kell&relation=embedded&count=1".to_string());
        let mut other = regiment.clone();
        other.push(hero(4));
        let (rows, all) = drawn("", &other);
        let on = |rows: &[String], level: &str| rows.iter().filter(|r| r.starts_with(level)).cloned().collect::<Vec<_>>();
        assert_eq!((on(&rows, "1 "), &all), (vec!["1 1st–2nd Battalion: 2 × 520 PERS [2] 2".into(), "1 3rd Battalion: 520 [] 1".into()], &total));
        assert_eq!(on(&rows, "3 "), ["3 1st–3rd Platoon: 30 × 30 PERS [4] 30", "3 1st–3rd Platoon: 12 × 30 PERS [4] 12", "3 1st–2nd Platoon: 2 × 30 PERS [2] 2", "3 3rd Platoon: 30 [] 1"]);
        for look in ["", "levels=4"] {
            assert_eq!(drawn(look, &other).0.last().unwrap(), "4 Sgt Kell: 1 [] 1");
        }
        let platoon = other.len() - 5;
        other[platoon].1 += "&collapsed=1";
        assert_eq!(drawn("", &other).0.split_off(rows.len() - 3), ["3 3rd Platoon: 30 [1] 4", "4 Sgt Kell: 1 [] 1"]);
        let mut other = regiment.clone();
        let second = other.iter().skip(2).position(|u| u.0 == 1).unwrap() + 2;
        other.insert(second, hero(1));
        assert_eq!(drawn("", &other).0, [&stacked.map(String::from)[..], &["1 Sgt Kell: 1 [] 1".into()]].concat());
        // the last level shown, and a collapsed unit, hold all that is under them, stacked or not, and stay in the key's table
        let (rows, all) = drawn("levels=2", &regiment);
        assert_eq!((rows, &all), (vec![stacked[0].to_string(), "1 1st–3rd Battalion: 3 × 520 PERS [3] 198".into()], &total));
        regiment[0].1 = regiment[0].1.replace("&stacksubs=1", "");
        regiment[1].1 += "&collapsed=1&stacksubs=1";
        let (rows, all) = drawn("levels=3", &regiment);
        assert_eq!((rows.len(), rows[1].as_str(), rows[3].as_str(), &all), (14, "1 1st Battalion: 520 [1] 66", "2 1st Company: 100 [1] 13", &total));
        list("levels=2", &regiment, |units| arrange(units, |list, _| assert!(list.len() == 4 && (0..4).all(|i| leads(list, i)))));
        // a formation with its subordinates left out is not stacked with a unit that has none, or it would drop out of that table
        let coys = |two: &str| [(0, "name=Bn&stacksubs=1"), (1, "name=1st Coy&count=40"), (1, two), (2, "name=P&count=30"), (1, "name=3rd Coy&hqcount=10&collapsed=1"), (2, "name=P&count=30")].map(|(depth, unit)| (depth, unit.to_string()));
        for (look, two) in [("", "name=2nd Coy&hqcount=10&collapsed=1"), ("levels=2", "name=2nd Coy&hqcount=10")] {
            let tree = coys(two);
            assert_eq!(drawn(look, &tree).0, ["0 Bn: 120 [] 1", "1 1st Coy: 40 [] 1", "1 2nd–3rd Coy: 2 × 40 PERS [2] 4"], "{look}");
            list(look, &tree, |units| arrange(units, |list, _| assert_eq!([0, 1, 2].map(|i| leads(list, i)), [true, false, true], "{look}")));
        }
        // nor does any other chart, in either view, lose a unit or a figure, whatever it stacks and collapses
        let mut throw = dice(11);
        for round in 0..300 {
            let mut tree = vec![(0, "name=HQ".to_string())];
            while tree.len() < 3 + round / 10 {
                let depth = if round % 2 == 1 && throw(8) == 0 { 0 } else { 1 + throw(tree[tree.len() - 1].0 + 1) };
                let some = |throw: &mut dyn FnMut(usize) -> usize, of: &[&str]| of.get(throw(of.len() * 2)).map_or(String::new(), |f| format!("&{f}"));
                let mut unit = format!("name={}", nth(1 + throw(4)));
                unit += &some(&mut throw, &["count=9", "count=9", "count=40?", "count=8+", "count=4 tanks", "hqcount=3"]);
                unit += &some(&mut throw, &["wargear=2 Atlas", "wargear=1 Chimera, Vox", "hqkit=1,000 rounds", "standing=hostile"]);
                unit += &some(&mut throw, &["relation=attached", "relation=support", "relation=detached", "attachedto=1st", "attachedto=3rd", "relation=embedded", "relation=embedded&attachedto=2nd"]);
                unit += &some(&mut throw, &["collapsed=1", "stacksubs=1", "stacksubs=1"]);
                unit += &some(&mut throw, &["stack=2", "stack=3", "override=1", "override=1"]);
                tree.push((depth, unit));
            }
            // in a theme that draws every affiliation alike, where a hostile unit must still not stack with a friendly one
            let looks = ["", "levels=2", "levels=3", "stacksubs=1", "levels=3&stacksubs=1"].map(|look| format!("mode=40k&style=typescript&{look}"));
            for view in ["", VIEWS[0].0] {
                let of = |deployed: bool, look: &str| {
                    let kit = |t: &Tally| t.kit.iter().map(|k| (k.0.clone(), k.2)).collect::<std::collections::BTreeMap<_, _>>();
                    // of every command: in the deployment view the first may be another than in the chart as it is kept
                    let sum = |list: &[Unit]| tallies(list).iter().zip(list).filter(|(_, u)| u.0 == 0).map(|(t, _)| (t.pers(), kit(t))).collect::<Vec<_>>();
                    list(&format!("view={view}&{look}"), &tree, |units| if deployed { deploy(units, |list, _| sum(list)) } else { arrange(units, |list, _| sum(list)) })
                };
                for look in &looks {
                    assert_eq!(of(false, look), of(true, &looks[0]), "round {round}, view {view:?}, {look:?}: {tree:?}");
                    drawn(&format!("view={view}&{look}"), &tree);
                }
            }
        }
    }

    /// The title of a chart counts identical units as the comparison does, drawn, stacked or hidden.
    #[test]
    fn the_title_counts_identical_units() {
        for look in ["", "&collapsed=1", "&stacksubs=1"] {
            let tree = [(0, format!("name=A{look}")), (1, "name=B&stack=3".into()), (1, "name=C".into())];
            assert_eq!(list("", &tree, |units| arrange(units, |list, _| describe_chart(list))), "A: order of battle, 5 units", "{look}");
        }
        // so does a symbol that stands for several, but under a stacked unit it has, as its strength, those of one. A link can't set the numbers that this is worked out from
        let says = |look: &str, tree: &[(usize, &str)]| list(look, tree, |units| arrange(units, |list, _| [list[1].1("count"), list[1].1("units"), describe_chart(list)]));
        assert_eq!(says("", &[(0, "name=A&stacksubs=1"), (1, "stack=2&count=20"), (1, "stack=2&count=20")]), ["4 units, 80 PERS", "4", "A: order of battle, 5 units"]);
        assert_eq!(says("", &[(0, "name=A&stack=2"), (1, "collapsed=1&many=0&above=0"), (2, "stack=3&count=5&many=7")]), ["15", "4", "A: order of battle, 10 units"]);
        // a strength that they state is not lost where the units under them leave the total open
        for (count, label) in [("120", "4 units, 480 PERS"), ("about 120 PERS", "2 \u{d7} 2 \u{d7} about 120 PERS")] {
            let own = format!("stack=2&hqcount=10&count={count}");
            assert_eq!(says("", &[(0, "name=A&stacksubs=1"), (1, &own), (2, ""), (1, &own), (2, "")])[0], label);
        }
        // six of each, though no more than four frames are drawn
        let lent = [(0, "name=A&stacksubs=1"), (0, "name=B&stack=3"), (1, "stack=2&count=10&attachedto=A"), (1, "stack=2&count=20&attachedto=A")];
        assert_eq!(says("view=deployment", &lent), ["12 units, 180 PERS", "12", "A and 1 more: deployment, 16 units"]);
    }

    /// The designations of identical units read as one: what they share once, and what follows on as a range.
    #[test]
    fn designations_read_as_one() {
        let cases: [(&[&str], &str); 13] = [
            (&["1st Company", "2nd Company", "3rd Company"], "1st–3rd Company"),
            (&["10th Sqn", "9th Sqn", "1st Sqn", "2nd Sqn", "", "2nd Sqn"], "1st–2nd, 9th–10th Sqn"),
            (&["Company A", "Company B", "Company D"], "Company A–B, D"),
            (&["Squad 1, 3rd Platoon", "Squad 2, 3rd Platoon"], "Squad 1–2, 3rd Platoon"),
            (&["7", "8"], "7–8"),
            (&["Ironguard", "Hearthguard"], "Ironguard, Hearthguard"),
            (&["Ironguard", "Ironguard"], "Ironguard"),
            (&["Ironguard", "Ironguard 2nd"], "Ironguard, Ironguard 2nd"),
            (&["I Company", "II Company"], "I, II Company"),
            (&["1A Coy", "1B Coy"], "1A, 1B Coy"),
            (&["64th", "A"], "64th, A"),
            (&["The Ironguard of the East", "Hammerers of the Deep", "The Long Watch", "Oathkeepers"], "The Ironguard of the East and 3 more"),
            (&["", " "], ""),
        ];
        for (names, said) in cases {
            assert_eq!(together(&names.iter().map(|n| n.to_string()).collect::<Vec<_>>()), said, "{names:?}");
        }
    }

    /// A stacked unit states the strength and the equipment of one unit, and shows those of all that it stands for, as does
    /// every total above it, in both views and wherever it is attached: nobody is lost or counted twice.
    #[test]
    fn a_stack_multiplies_what_one_unit_states() {
        // each symbol: its designation, strength and equipment, and its frames
        let drawn = |view: &str, tree: &[(usize, &str)]| {
            list(view, tree, |units| {
                arrange(units, |list, _| {
                    let t = tallies(list);
                    (0..list.len()).map(|i| format!("{}: {}/{} [{}]", list[i].1("name"), shown(list, &t, i).0, list[i].1("wargear"), copies(list[i].1))).collect::<Vec<_>>()
                })
            })
        };
        for (count, wargear, all) in [
            ("100", "3 Leman Russ, axes", "A: 300/9 Leman Russ, axes [3]"),
            ("1,250", "1,200 Spears,2 Atlas", "A: 3,750/3,600 Spears, 6 Atlas [3]"),
            ("40?", "", "A: 120?/ [3]"),
            ("8+", "Vox", "A: 24+/Vox [3]"),
            ("4 tanks", "", "A: 3 \u{d7} 4 tanks/ [3]"),
            ("100 PERS", "", "A: 300/ [3]"),
            ("", "", "A: / [3]"),
        ] {
            let unit = format!("name=A&labels=1&stack=3&count={count}&wargear={wargear}");
            assert_eq!(drawn("", &[(0, &unit)]), [all]);
            // the form's picture of the unit shows the same as the chart
            list("", &[(0, &unit)], |units| assert_eq!(render(units[0].1), arrange(units, |list, _| carry(list[0].1, &[]).0)));
        }
        // two battalions alike, each with a headquarters of 10, three rifle companies and a mortar platoon: under them are
        // drawn the units of one, and over them the total is of both
        let regiment = |mortars: &str, guard: &str| vec![
            (0, "name=Regiment&hqcount=5".to_string()),
            (1, "name=Battalion&stack=2&hqcount=10&hqkit=1 Chimera".into()),
            (2, "name=Rifles&stack=3&count=100&wargear=4 Chimeras".into()),
            (2, format!("name=Mortars&count=30&wargear=6 Mortars{mortars}")),
            (1, format!("name=Guard&count=31{guard}")),
        ];
        let at = |view: &str, tree: &[(usize, String)]| drawn(view, &tree.iter().map(|u| (u.0, u.1.as_str())).collect::<Vec<_>>());
        let assigned = ["Regiment: 716/ [1]", "Battalion: 680/ [2]", "Rifles: 300/12 Chimeras [3]", "Mortars: 30/6 Mortars [1]", "Guard: 31/ [1]"];
        assert_eq!(at("", &regiment("", "")), assigned);
        assert_eq!(at("", &regiment("&attachedto=Guard", "")), assigned);
        // the mortars of both battalions go to the guard, or to the rifle companies of the battalion that they are in
        assert_eq!(at("view=deployment", &regiment("&attachedto=Guard", "")), ["Regiment: 716/ [1]", "Battalion: 620/ [2]", "Rifles: 300/12 Chimeras [3]", "Guard: 91/ [1]", "Mortars: 60/12 Mortars [2]"]);
        assert_eq!(at("view=deployment", &regiment("&attachedto=Rifles", "")), ["Regiment: 716/ [1]", "Battalion: 680/ [2]", "Rifles: 330/12 Chimeras [3]", "Mortars: 30/6 Mortars [1]", "Guard: 31/ [1]"]);
        // one unit attached to one that there are two of is shared between them, by an estimate where it does not divide
        assert_eq!(at("view=deployment", &regiment("", "&attachedto=Mortars")), ["Regiment: 716/ [1]", "Battalion: 711/ [2]", "Rifles: 300/12 Chimeras [3]", "Mortars: 45?/6 Mortars [1]", "Guard: 31/ [1]"]);
        // none of it is lost above, whether or not the unit it joins is overridden, nor is its one gun left out of that one's total
        for more in ["", "&override=1"] {
            let tree = [(0, "name=Regiment".to_string()), (1, "name=Battalion&stack=2".into()), (2, format!("name=Company&count=100{more}")), (3, "name=Platoon&count=80".into()), (1, "name=Gun&count=5&wargear=1 Mortar&attachedto=Company".into())];
            let whole = |view: &str| list(view, &tree, |units| arrange(units, |list, _| tallies(list)[..3].iter().map(|t| t.told().join(", ")).collect::<Vec<_>>()));
            let (all, one) = if more.is_empty() { ("165", "82?") } else { ("205", "102?") };
            assert_eq!(whole("")[0], format!("{all}, 1 Mortar"));
            assert_eq!(whole("view=deployment"), [format!("{all}, 1 Mortar"), format!("{all}, 1 Mortar"), format!("{one}, 1 Mortar")]);
        }
        // whatever is stacked, attached and collapsed, the whole holds the same in both views
        let mut throw = dice(5);
        for round in 0..300 {
            let mut tree = vec![(0, "name=HQ&hqcount=4".to_string())];
            while tree.len() < 3 + round / 20 {
                let depth = 1 + throw(tree[tree.len() - 1].0 + 1);
                let mut unit = format!("name=U{}&stack={}&count={}&hqcount={}&wargear={} Atlas", tree.len(), 1 + throw(4), 1 + throw(50), throw(9), 1 + throw(5));
                if throw(3) == 0 {
                    unit += &format!("&attachedto=U{}", 1 + throw(tree.len() + 2));
                }
                tree.push((depth, unit + ["", "&collapsed=1", "&stacksubs=1"][throw(3)]));
            }
            let whole = |view: &str| list(view, &tree, |units| arrange(units, |list, _| tallies(list)[0].told()));
            assert_eq!(whole("view=deployment"), whole(""), "{tree:?}");
        }
    }

    /// A formation whose figures differ from its total is listed, with the unit that can be told to override it. One that is
    /// told so is not, and its own figures count above it, in both views. The form is told what its strength comes to.
    #[test]
    fn a_total_that_differs_is_flagged_until_it_is_overridden() {
        let tree = |more: &str| vec![
            (0, "name=Regiment".to_string()),
            (1, format!("name=Battalion&stack=2&count=500&wargear=9 Chimeras, 2 Atlas&hqcount=20{more}")),
            (2, "name=Rifles&stack=3&count=100&wargear=3 Chimeras".into()),
            (2, "name=Mortars&count=30&wargear=1 Atlas&attachedto=Guard".into()),
            (1, "name=Guard&count=50".into()),
        ];
        let (plain, told) = (tree(""), tree("&override=1"));
        let odd = ["strength is 500, but the HQ element and subordinate units total 350", "equipment lists 2 Atlas, but the HQ element and subordinate units total 1"];
        assert_eq!(list("", &plain, checks), [(format!("Battalion: {}; {}.", odd[0], odd[1]), Some(1))]);
        assert_eq!(list("", &told, checks), []);
        let whole = |view: &str, tree: &[(usize, String)]| list(view, tree, |units| arrange(units, |list, _| (0..list.len()).map(|i| list[i].1("count") + "/" + &tallies(list)[i].told().join(", ")).collect::<Vec<_>>()));
        assert_eq!(whole("", &plain)[..2], ["/750, 18 Chimeras, 2 Atlas", "1,000/700, 18 Chimeras, 2 Atlas"]);
        assert_eq!(whole("", &told)[..2], ["/1,050, 18 Chimeras, 4 Atlas", "1,000/1,000, 18 Chimeras, 4 Atlas"]);
        // the mortars leave it with 30 fewer in each battalion, and are 60 more in the guard
        assert_eq!(whole("view=deployment", &told), ["/1,050, 18 Chimeras, 4 Atlas", "940/940, 18 Chimeras, 2 Atlas", "300/300, 9 Chimeras", "110/110, 2 Atlas", "60/60, 2 Atlas"]);
        // a total that is only a floor is at odds with less than that, and with nothing else
        let floor = |count: &str| list("", &[(0, format!("name=A&count={count}")), (1, "count=40".into()), (1, "name=B".into())], checks);
        assert_eq!(floor("30"), [("A: strength is 30, but the HQ element and subordinate units total at least 40.".to_string(), Some(0))]);
        assert_eq!((floor("40"), floor("41"), floor("30?")), (vec![], vec![], vec![]));
        // an override with the strength left blank keeps the equipment alone, and the strength is still added up
        let blank = [(0, "name=Regiment"), (1, "name=Battalion&override=1&wargear=9 Leman Russ&hqcount=20"), (2, "name=Rifles&count=100&wargear=3 Leman Russ")];
        assert_eq!(list("", &blank, |units| tallies(units)[0].told()), ["120", "9 Leman Russ"]);
        // the form's words for a unit and all under it, whether or not it is overridden
        let form = |at: usize, tree: &[(usize, String)]| list("", &tree[at..branch(tree, at)], figures);
        assert_eq!(form(0, &told), ("Calculated total: 1,050 PERS.".to_string(), vec![]));
        assert_eq!(form(1, &told).0, "Strength of one unit. 2 units: 1,000 PERS. Calculated total: 350 PERS. Leave blank to use it.");
        assert_eq!((form(1, &told).1, form(1, &plain).1), (odd.map(String::from).to_vec(), odd.map(String::from).to_vec()));
        assert_eq!(list("view=both", &plain[..1], figures).0, "");
        assert_eq!(list("view=both", &plain, figures).0, "Calculated total on the administrative chart: 750 PERS.");
        assert_eq!((form(2, &told).0.as_str(), form(4, &told).0.as_str()), ("Strength of one unit. 3 units: 300 PERS.", ""));
    }

    /// Two forces are compared by what the strength of each chart counts: every unit as often as it is there, and none that is in
    /// support, detached or of another affiliation, nor what is under one. What neither force has anything of is left out.
    #[test]
    fn forces_are_compared() {
        let ours = |mortars: &str| [
            (0, "size=regiment&name=1st&commander=Varn&hqcount=20".to_string()),
            (1, "size=battalion&stack=2&icon=infantry".into()),
            (2, "size=company&stack=3&icon=infantry&count=100&wargear=2 Chimeras&status=bloodied".into()),
            (3, "relation=embedded&name=Hero&size=company&status=destroyed".into()),
            (1, "size=battalion&relation=support&count=900".into()),
            (2, format!("size=company&icon=mortar&count=50{mortars}")),
            (1, "size=company&standing=hostile&count=70".into()),
            (1, "size=company&relation=detached&count=60".into()),
            (0, "size=company&name=2nd&commander=Thale&icon=armour&count=30&wargear=9 Leman Russ".into()),
            (1, "size=squad&relation=support&icon=infantry&count=8".into()),
            (0, "size=regiment&command=1&feint=1&icon=armour&inscription=RHQ, rear&count=5".into()),
        ];
        let theirs = [(0, "title=Waaagh!&name=Orks&count=200?"), (0, "size=company&standing=hostile&commander=Skarmog&count=40")];
        let rows = |view: &str, mortars: &str| list(&format!("mode=40k&view={view}"), &ours(mortars), |a| list("mode=40k", &theirs, |b| (force(a), force(b), compare([a, b]))));
        let (a, b, told) = rows("", "");
        assert_eq!((a.as_str(), b.as_str()), ("1st and 2 more", "Waaagh!"));
        let told: Vec<_> = told.iter().map(|(what, [a, b])| (*what, a.as_str(), b.as_str())).collect();
        assert_eq!(told, [
            ("Commander", "Varn, Thale", "\u{2013}"),
            ("Strength", "655 PERS", "200? PERS"),
            ("Force ratio", "3.3", "1"),
            ("Units", "11", "1"),
            ("Regiment / Chapter", "1", "0"),
            ("Battalion", "2", "0"),
            ("Company / battery", "7", "0"),
            ("Headquarters", "1", "0"),
            ("Echelon unspecified", "0", "1"),
            ("Embedded individuals", "6", "0"),
            ("Understrength", "6", "0"),
            ("Feint or dummy", "1", "0"),
            ("Units without subordinates", "6 \u{d7} Infantry, 1 \u{d7} Armour, 1 \u{d7} RHQ", "1 \u{d7} Type unspecified"),
            ("Equipment", "12 Chimeras, 9 Leman Russ", "\u{2013}"),
        ]);
        // a battery of the battalion in support that is attached to the 2nd is part of the force where the chart shows it there
        assert_eq!((rows("", "&attachedto=2nd").2[1].1[0].as_str(), rows("deployment", "&attachedto=2nd").2[1].1[0].as_str()), ("655 PERS", "705 PERS"));
        assert_eq!(rows("deployment", "&attachedto=2nd").2[3], ("Units", ["12".to_string(), "1".into()]));
        // no ratio to a force of unknown strength
        assert!(list("mode=40k", &theirs[..1], |a| list("mode=40k", &[(0, "name=Z")], |b| compare([a, b]))).iter().all(|r| r.0 != "Force ratio"));
        // what a link holds is not to be trusted: a name and equipment longer than the form lets them be are cut
        let long = "W".repeat(1000);
        assert_eq!(list("", &[(0, format!("name={long}"))], force).len(), MAX_TEXT);
        assert_eq!(kit_of(&format!("1 {long}"))[0].1.len(), MAX_TEXT);
        // an echelon that both modes have is one row, among those of each mode in their order
        let sizes = |mode: &str, sizes: &[&str], other: &[Unit]| list(mode, &sizes.iter().map(|s| (0, format!("size={s}"))).collect::<Vec<_>>(), |a| compare([a, other]));
        let mixed = list("mode=40k", &["team", "battalion", "army", "regiment"].map(|s| (0, format!("size={s}"))), |b| sizes("", &["band", "regiment", "regiment", "host"], b));
        let mixed: Vec<_> = mixed.iter().skip(1).map(|(what, [a, b])| (*what, a.as_str(), b.as_str())).collect();
        assert_eq!(mixed[..6], [("Great host", "1", "0"), ("Army / Throng", "0", "1"), ("Regiment", "2", "1"), ("Battalion", "0", "1"), ("Fire team / crew", "0", "1"), ("Band", "1", "0")]);
        // a force is called after the top unit that its chart draws first, under the commanders of those that it draws at the
        // top, and has no top unit of another affiliation
        let led = |view: &str, tree: &[(usize, &str)]| list(&format!("mode=40k&view={view}"), tree, |a| [force(a), compare([a, a])[0].1[0].clone()]);
        let tops = [(0, "name=1st&commander=Varn&attachedto=2nd"), (0, "name=2nd&commander=Thale"), (0, "name=Camp&commander=Skarmog&standing=hostile")];
        assert_eq!([led("", &tops), led("deployment", &tops)], [["1st and 1 more", "Varn, Thale"], ["2nd", "Thale"]]);
        // a commander's label is told whole, as the chart draws it
        let long = "Varn ".repeat(MAX_LABEL / 5).trim_end().to_string();
        assert_eq!(led("", &[(0, &format!("commander={long}"))])[1], long);
    }

    /// A comparison in one picture, to be saved: no line of its table is over another, and both charts are whole under it, all on
    /// the sheet.
    #[test]
    fn a_comparison_is_saved_in_one_picture() {
        let of = |mode: &str, tree: &[(usize, &str)]| list(&format!("mode={mode}"), tree, |units| arrange(units, |list, _| dress(&chart(list).0, list[0].1)));
        let charts = [of("40k", &[(0, "name=A&labels=1"), (1, "name=B&labels=1"), (1, "name=C&labels=1")]), of("", &[(0, "name=D&labels=1")])];
        let rows = [("Commander", ["Varn".to_string(), "\u{2013}".into()]), ("Platoon / squadron of vehicles", ["1".into(), "4".into()]), ("Equipment", ["28 Chimeras, ".repeat(9), "W".repeat(MAX_TEXT)])];
        let svg = facing(charts.each_ref().map(String::as_str), ["Taros <1st>", &"Waaagh! ".repeat(12)], &rows);
        assert!(svg.contains("<title>Taros &lt;1st&gt; and Waaagh!") && svg.matches("<svg ").count() == 1);
        let (first, rest) = svg.split_once(content(&charts[0])).unwrap();
        let ((table, _), (second, _)) = (first.split_once("<g ").unwrap(), rest.split_once(content(&charts[1])).unwrap());
        // the sheet, and every line of the table
        let mut lines = paths(table).into_iter().map(|p| p.1.iter().flat_map(|s| s.0.clone()).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |e, p| [e[0].min(p.0), e[1].min(p.1), e[2].max(p.0), e[3].max(p.1)]));
        let (sheet, lines) = (lines.next().unwrap(), lines.collect::<Vec<_>>());
        let apart = |a: &[f64; 4], b: &[f64; 4], by: f64| a[2] + by < b[0] || b[2] + by < a[0] || a[3] + by < b[1] || b[3] + by < a[1];
        // where each chart is: moved with its group, and that with the group of both
        let moved = |part: &str| part.rsplit("translate(").next().unwrap().split(')').next().unwrap().split(',').map(|n| n.parse().unwrap()).collect::<Vec<f64>>();
        let both = moved(first.rsplit_once("<g ").unwrap().0);
        let places = [(first, &charts[0]), (second, &charts[1])].map(|(part, chart)| {
            let (at, [x, y, w, h]) = (moved(part), viewbox(chart));
            let (x, y) = (both[0] + at[0] + x, both[1] + at[1] + y);
            [x, y, x + w, y + h]
        });
        // the names on one line and two, and rows of three lines, of three, and of a label with three lines and one beside it
        assert_eq!(lines.len(), 3 + 3 + 3 + 5);
        assert!(apart(&places[0], &places[1], 100.0));
        for (i, a) in lines.iter().enumerate() {
            assert!(lines[..i].iter().all(|b| apart(a, b, 8.0)) && a[3] < places[0][1].min(places[1][1]), "line {i}: {a:?} in {lines:?} over {places:?}");
        }
        for a in lines.iter().chain(&places) {
            assert!(sheet[0] < a[0] && sheet[1] < a[1] && a[2] < sheet[2] && a[3] < sheet[3], "{a:?} on {sheet:?}");
        }
    }

    /// Two charts wider than the table over them are whole on the sheet, and no line has more letters than it is drawn with.
    #[test]
    fn a_comparison_has_room_for_wide_charts_and_long_lines() {
        let tree: Vec<_> = (0..12).map(|i| (usize::from(i > 0), "name=A&labels=1")).collect();
        let wide = list("mode=40k", &tree, |units| arrange(units, |list, _| dress(&chart(list).0, list[0].1)));
        let [x, _, w, _] = viewbox(&facing([&wide, &wide], ["A", "B"], &[]));
        assert!(x + w > viewbox(&wide)[2] && -x > viewbox(&wide)[2]);
        assert_eq!(wrap("aaaa bbbb cccc", &|t| t.len() as f64, 9.0), ["aaaa bbbb", "cccc"]);
    }

    /// Both views in one picture, to be saved: each chart whole, under its name, clear of the other.
    #[test]
    fn both_views_are_saved_in_one_picture() {
        // three units, on the deployment chart in a column, narrower than its name, or with a row of eight more
        for (mode, more) in [("", 0), ("40k", 0), ("40k", 8)] {
            let mut tree = vec![(0, "name=A&title=Taros <1st>&labels=1&scale=50"), (1, "name=B&labels=1"), (1, "name=C&labels=1&attachedto=B")];
            tree.extend(vec![(1, "name=D&labels=1"); more]);
            let of = |view: &str| list(&format!("mode={mode}&view={view}"), &tree, |units| arrange(units, |list, _| dress(&chart(list).0, list[0].1)));
            let (charts, get) = ([of("both"), of("deployment")], |k: &str| match k { "scale" => "50".into(), "mode" => mode.to_string(), _ => String::new() });
            assert!(charts[0] != charts[1]);
            let svg = pair([&charts[0], &charts[1]], ["Administrative chart", VIEWS[0].1], &get);
            assert!(svg.contains(&format!("<title>Taros &lt;1st&gt;: order of battle and deployment, {} units</title>", 3 + more)) && svg.matches("<svg ").count() == 1);
            let ([a, b], [x, y, w, h]) = ([viewbox(&charts[0]), viewbox(&charts[1])], viewbox(&svg));
            // what comes before each chart: its name, and where it is moved to
            let (first, rest) = svg.split_once(content(&charts[0])).unwrap();
            let [(names, at), (named, to)] = [first, rest.split_once(content(&charts[1])).unwrap().0].map(|part| {
                let name = paths(part)[0].1.iter().flat_map(|s| s.0.clone()).fold([f64::MAX, f64::MIN], |e, p| [e[0].min(p.0), e[1].max(p.0)]);
                (name, part.rsplit("translate(").next().unwrap().split(',').next().unwrap().parse::<f64>().unwrap())
            });
            let (at, to) = ([at + a[0], at + a[0] + a[2]], [to + b[0], to + b[0] + b[2]]);
            for (left, right) in [(names, named), (at, to)] {
                assert!(0.0 <= left[0] && left[1] + APART <= right[0] + 0.1 && right[1] <= w, "{mode} {more}: {left:?} and {right:?} in {w}");
            }
            assert!((names[0] + names[1] - at[0] - at[1]).abs() < 4.0 && (named[0] + named[1] - to[0] - to[1]).abs() < 4.0, "{mode} {more}: each name is over the middle of its chart");
            assert_eq!((x, y, h, more == 0 || w == round(a[2] + APART + b[2])), (0.0, 0.0, round(100.0 + a[3].max(b[3])), true));
            assert!(svg.contains(&format!(" width=\"{}\" height=\"{}\"", (w / 2.0).round(), (h / 2.0).round())), "{}", &svg[..300]);
        }
    }

    /// The key's entries for a chart of `tree` (depth, fields), every unit with the chart-wide fields `look`, the mark
    /// read out last if there is one, and what its checks list.
    fn keyed(look: &str, tree: &[(usize, &str)]) -> (Vec<Item>, Vec<String>) {
        let maps: Vec<HashMap<&str, &str>> = tree.iter().map(|u| look.split('&').chain(u.1.split('&')).filter_map(|p| p.split_once('=')).collect()).collect();
        let gets: Vec<_> = maps.iter().map(|m| move |k: &str| m.get(k).copied().unwrap_or("").to_string()).collect();
        let units: Vec<Unit> = tree.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
        let (mut items, reading) = legend(&units, style(units[0].1));
        // known by its own place, never by its words: a colour of that name is an entry like any other
        assert!(reading.as_ref().is_none_or(|r| r.3 == READING && r.2 == 1.0));
        items.extend(reading);
        (items, checks(&units).into_iter().map(|c| c.0).collect())
    }

    /// What a unit makes its own the key shows, each once, in the order the chart first shows it: each livery,
    /// rim and hatching, a swatch for each named colour, its own device in place of the icon it covers and its
    /// badge, by their names or plainly, each kind of honour, an echelon as it is written out, and last, only
    /// where the chart uses a row a unit writes of its own, a mark that reads out its fields. Its title names its
    /// device in place of the icon.
    #[test]
    fn key_knows_its_own() {
        assert!(!keyed("", &[(0, "folk=dwarf&stack=9")]).0.iter().any(|i| i.3 == MARKS[3]), "more units in one than the form offers are one");
        let device = "M0,0 L30,0 L30,20 Z";
        let dressed = "folk=dwarf&icon=lord&size=army&fill=custom&colour=#2a3f7e&colourname=Clan Ironhand&livery=perpale&colour2=#c0392b&rim=double&hatch=crossed&charge=custom&chargecolour=#f4ecd8";
        let anvil = format!("folk=dwarf&icon=foot&size=regiment&sizetext=CLAN&pips=3&pip=rune&emblem={device}&emblemname=The Anvil");
        let badged = format!("folk=dwarf&icon=crossbows&badge={BADGE}&badgename=Clan Ironhand&pips=2&pip=rune&rim=heavy");
        let unnamed = "folk=dwarf&icon=spears&emblem=M0,0 L9,9 L0,9 Z&livery=perpale&colour2=#c0392b".to_string();
        let pictured = format!("folk=dwarf&icon=foot&emblem={PNG}&emblemname=Banner&hatch=upright");
        let tree = [(0, dressed), (1, anvil.as_str()), (1, badged.as_str()), (1, unnamed.as_str()), (1, pictured.as_str())];
        let (items, checked) = keyed("", &tree);
        let words: Vec<&str> = items.iter().map(|i| i.3.as_str()).collect();
        let at = |w: &str| words.iter().position(|v| *v == w).unwrap_or_else(|| panic!("no {w:?} in {words:?}"));
        for w in ["Livery: vertical halves", "Double outline", "Heavy outline", "Crossed hatching", "Vertical hatching", "The Anvil", "Custom icon", "Banner", "Rune honours", "Regiment", "Label positions"] {
            assert_eq!(words.iter().filter(|v| **v == w).count(), 1, "{w} in {words:?}");
        }
        // a colour and a badge of one name are each shown, the swatch in the colour itself
        assert_eq!(words.iter().filter(|v| **v == "Clan Ironhand").count(), 2, "{words:?}");
        assert!(items.iter().any(|i| i.3 == "Clan Ironhand" && i.0.contains("fill=\"#2a3f7e\"") && paths(&i.0).len() == 1));
        // in the order the chart shows them: the frames' dress, then the icons and the devices in theirs, the echelons,
        // honours, badges, and the mark read out last
        assert!(at("Livery: vertical halves") < at("The Anvil") && at("The Anvil") < at("Regiment") && at("Regiment") < at("Rune honours"));
        assert_eq!(*words.last().unwrap(), READING);
        // the icons a device covers are not named, the one it does not cover is; a picture is worn as a device is
        let label = |id: &str| ICONS.iter().find(|a| a.id == id).unwrap().label;
        assert!(words.contains(&label("lord")) && words.contains(&label("crossbows")) && !words.contains(&label("foot")) && !words.contains(&label("spears")), "{words:?}");
        assert!(items[at("Banner")].0.contains("<image href=\"data:image/png;base64,"));
        // the echelon as the unit writes it out
        let plain = keyed("", &[(0, "folk=dwarf&size=regiment")]).0;
        let regiment = |items: &[Item]| items.iter().find(|i| i.3 == "Regiment").unwrap().0.clone();
        assert_ne!(regiment(&plain), regiment(&keyed("", &[(0, "folk=dwarf&size=regiment&sizetext=CLAN")]).0));
        assert_eq!(items[at("Regiment")].0, regiment(&keyed("", &[(0, "folk=dwarf&size=regiment&sizetext=CLAN")]).0));
        // and the marks as well, where another unit of that echelon draws them, and each way it is written out once
        let both = keyed("", &[(0, "folk=dwarf&size=regiment&sizetext=CLAN"), (1, "folk=dwarf&size=regiment"), (1, "folk=dwarf&size=regiment&sizetext=CLAN"), (1, "folk=dwarf&size=regiment&sizetext=HOLD")]).0;
        let regiments: Vec<&String> = both.iter().filter(|i| i.3 == "Regiment").map(|i| &i.0).collect();
        assert_eq!(regiments.len(), 3, "{:?}", both.iter().map(|i| &i.3).collect::<Vec<_>>());
        assert!(regiments.contains(&&regiment(&plain)));
        // two devices are one where their fields are, named or not, and else each has its entry, named alike or not
        let devices = |a: &str, b: &str| keyed("", &[(0, &format!("emblem={a}")), (1, &format!("emblem={b}")), (1, &format!("badge={a}")), (1, &format!("badge={b}"))]).0.iter().filter(|i| OWN.contains(&i.3.as_str())).count();
        assert_eq!([devices(device, device), devices(device, "M0,0 L9,9 L0,9 Z"), devices(&format!("{device}&emblemname=Anvil&badgename=Anvil"), "M0,0 L9,9 L0,9 Z&emblemname=Anvil&badgename=Anvil")], [2, 4, 0]);
        let named_alike = keyed("", &[(0, &format!("emblem={device}&emblemname=Anvil")), (1, "emblem=M0,0 L9,9 L0,9 Z&emblemname=Anvil")]).0;
        assert_eq!(named_alike.iter().filter(|i| i.3 == "Anvil").count(), 2);
        assert!(checked.is_empty(), "{checked:?}");
        // the label positions sample only for a chart that uses one of the customised rows, drawn under the grid
        for row in ["tag1=IX", "tag2=3", "sizetext=COY", "labels=1&motto=Stone remembers", "labels=1&deeds=Hollow Pass", &format!("labels=1&deeds=Hollow Pass&badge={BADGE}")] {
            let (items, _) = keyed("", &[(0, &format!("icon=foot&{row}"))]);
            assert_eq!(items.last().unwrap().3, READING, "{row}");
        }
        // a badge alone calls up nothing, its place in the mark read out with nothing to read
        for not in ["tag1=IX&mod1=shields", "motto=Stone remembers", "labels=1&display=names&motto=Stone remembers", "labels=1&name=Ironguard&commander=Borri", &format!("badge={BADGE}"), &format!("labels=1&name=Ironguard&badge={BADGE}")] {
            assert!(keyed("", &[(0, &format!("icon=foot&{not}"))]).0.iter().all(|i| i.3 != READING), "{not}");
        }
        // a name of the user's that is the mark read out's words is only a name: its swatch, in the grid
        let (items, reading) = legend(&[(0, &|k: &str| match k { "fill" => "custom".into(), "colour" => "#2a3f7e".into(), "colourname" => READING.into(), _ => String::new() })], &LOOKS[0]);
        assert!(reading.is_none() && items.last().is_some_and(|i| i.3 == READING && i.0.contains("#2a3f7e")));
        // the mark read out at its own size, its fields' names as tall as the key's words: `keyed` sees it
        let read = |mode: &str| keyed(&format!("mode={mode}"), &[(0, "labels=1&name=Ironguard&motto=Stone remembers")]).0.pop().unwrap().0;
        let (fantasy, grim) = (read(""), read("40k"));
        assert!(fantasy != grim && paths(&fantasy).len() == 1 + 2, "a frame, and the name and the motto: {fantasy}");
        let (svg, ..) = grim_chart("legend=1", &[(0, "folk=dwarf&icon=foot&labels=1&name=Ironguard")]);
        let (read_out, ..) = grim_chart("legend=1", &[(0, "folk=dwarf&icon=foot&labels=1&name=Ironguard&motto=Stone remembers")]);
        assert!(viewbox(&read_out)[3] > viewbox(&svg)[3] + 150.0, "{:?} {:?}", viewbox(&read_out), viewbox(&svg));
        // its title names its device in place of the icon it covers, by its name or not at all, and an inscription still covers both
        let named = |pairs: &str| describe(&|k| pairs.split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == k).map_or(String::new(), |p| p.1.to_string()));
        assert_eq!(named(&format!("folk=dwarf&icon=foot&emblem={device}&emblemname=The Anvil")), "Dwarf, The Anvil");
        assert_eq!(named(&format!("folk=dwarf&icon=foot&emblem={device}")), "Dwarf");
        assert_eq!(named(&format!("folk=dwarf&icon=foot&emblem={device}&inscription=Iron")), "Dwarf, Iron");
        assert_eq!(named("folk=dwarf&icon=foot&emblem=picture:0123456789abcdef&emblemname=Gone"), "Dwarf, Infantry");
    }

    /// What does not add up, for what a unit makes its own: a unit with its own device is a type of its own, and a
    /// colour the user picked that stands too close to what lies behind it is named, never a look's own tones.
    #[test]
    fn checks_know_its_own() {
        let alike = |a: &str, b: &str| keyed("mode=40k&style=app6", &[(0, "folk=guard&icon=armour&size=company"), (1, &format!("folk=guard&icon=armour&wargear=3 Leman Russ&mod2=tracked&labels=1&name=A{a}")), (1, &format!("folk=guard&icon=armour&wargear=3 Leman Russ&mod2=wheeled&labels=1&name=B{b}"))]).1;
        assert_eq!(alike("", "").len(), 1);
        assert!(alike("", "&emblem=M0,0 L9,9 L0,9 Z").is_empty());
        assert_eq!(alike("&emblem=M0,0 L9,9 L0,9 Z", "&emblem=M0,0 L9,9 L0,9 Z").len(), 1, "the same device is the same type");
        assert_eq!(alike("&emblem=M0,0 L9,9 L0,9 Z&inscription=IX", "").len(), 1, "an inscription covers its device");
        // the contrast of WCAG: black on white is 21 to 1, a colour on itself 1 to 1
        assert!((contrast("#000000", "#FFFFFF") - 21.0).abs() < 1e-9 && (contrast("#2a3f7e", "#2a3f7e") - 1.0).abs() < 1e-9);
        assert!(hues_differ("#d9503f", "#4f8fcf") && !hues_differ("#4f8fcf", "#2d5f93") && !hues_differ("#777777", "#eeeeee") && hues_differ("#777777", "#4f8fcf"));
        let faint = |pairs: &str| keyed("", &[(0, &format!("icon=foot&labels=1&name=Ironguard&{pairs}"))]).1;
        // the mark's ink on a dark field of its own, a light charge of its own on a light field, and on a livery's second
        // colour; its two fills of one hue; in an outline look its own colour, its ink there, on the paper
        let cases = [
            ("fill=custom&colour=#2a3f7e", "Ironguard: the icon is too faint on the fill (contrast 1.8:1, needs 3:1)."),
            ("charge=custom&chargecolour=#c3d3ec", "Ironguard: the icon is too faint on the fill (contrast 1.2:1, needs 3:1)."),
            ("fill=custom&colour=#f4ecd8&livery=pale&colour2=#1c1612", "Ironguard: the icon is too faint on the second colour (contrast 1.0:1, needs 3:1)."),
            ("fill=custom&colour=#4f8fcf&livery=pale&colour2=#5a96d0", "Ironguard: the second colour is too faint on the fill (contrast 1.1:1, needs 3:1)."),
            // two hues, but too near in lightness for hue alone to tell them apart
            ("fill=custom&colour=#4f8fcf&livery=pale&colour2=#d9503f", "Ironguard: the second colour is too faint on the fill (contrast 1.2:1, needs 3:1)."),
            ("fill=custom&colour=#202020&livery=pale&colour2=#2a1010&icon=", "Ironguard: the second colour is too faint on the fill (contrast 1.1:1, needs 3:1)."),
            ("style=ranger&fill=custom&colour=#e0e4c8", "Ironguard: the custom colour is too faint on the background (contrast 1.0:1, needs 3:1)."),
            ("style=ranger&fill=custom&colour=#e0e4c8&charge=custom&chargecolour=#000000", "Ironguard: the custom colour is too faint on the background (contrast 1.0:1, needs 3:1)."),
            // 2.98 to 1, just under: 2.9, never 3.0
            ("fill=custom&colour=#636363", "Ironguard: the icon is too faint on the fill (contrast 2.9:1, needs 3:1)."),
        ];
        for (pairs, said) in cases {
            assert_eq!(faint(pairs), [said], "{pairs}");
        }
        // clean: a colour that reads, colours of two hues side by side, the look's own tones however close, and the
        // wells' colours while their choices are not made; and a stranger's colour that is none
        for pairs in ["fill=custom&colour=#c9a227", "fill=custom&colour=#4f8fcf&livery=pale&colour2=#e0b83c", "fill=dark", "fill=dark&livery=pale", "colour=#000000&colour2=#000000&chargecolour=#000000", "fill=custom&colour=\"><script>&charge=custom&chargecolour=NaN", "style=ranger&fill=custom&colour=#28509a",
            // nothing inside the frame, or only a picture, which keeps its own colours: no icon to read
            "fill=custom&colour=#2a3f7e&icon=", "fill=custom&colour=#2a3f7e&livery=pale&colour2=#1c1612&icon=nothing", &format!("fill=custom&colour=#2a3f7e&emblem={PNG}")] {
            assert!(faint(pairs).is_empty(), "{pairs}: {:?}", faint(pairs));
        }
        // a stack of them names each
        assert_eq!(keyed("", &[(0, "icon=foot&fill=custom&colour=#2a3f7e&labels=1&name=A"), (1, "icon=foot&fill=custom&colour=#2a3f7e")]).1.len(), 2);
    }

    /// Affiliations, relations and movement in the key, estimates and missing equipment in the checks, and foes in a stack.
    #[test]
    fn small_rules_hold() {
        let words = |look: &str, tree: &[(usize, &str)]| keyed(look, tree).0.into_iter().map(|i| i.3).collect::<Vec<_>>();
        let mixed = words("", &[(0, "folk=dwarf"), (1, "folk=dwarf&standing=foe&relation=detached"), (1, "folk=dwarf&direction=90")]);
        assert_eq!(mixed, ["Dwarf, friendly", "Dwarf, hostile", MARKS[4], ORGANIC, "Detached"]);
        assert!(!words("display=org", &[(0, "folk=dwarf&direction=90")]).contains(&MARKS[4].to_string()));
        let odd = |top: &str, sub: &str| keyed("", &[(0, top), (1, sub)]).1;
        assert!(odd("name=A&count=120", "count=100?").is_empty());
        assert_eq!(odd("name=A&wargear=4 Cannon", "wargear=2 Axes"), ["A: equipment lists 4 Cannon, but the HQ element and subordinate units total 0."]);
        // in black and white a foe's symbol looks like a friend's, and the two are still no stack
        let symbols = |two: &str| list("style=mono&stacksubs=1", &[(0, ""), (1, "count=100"), (1, two)], |units| arrange(units, |list, _| list.len()));
        assert_eq!((symbols("count=100"), symbols("count=100&standing=foe")), (2, 3));
        // the line down a column runs left of every symbol, and barbed wire reaches 6 either side of it
        let svg = list("flow=vertical", &[(0, ""), (1, ""), (1, "")], |units| chart(units).0);
        let west = paths(svg.split("<g transform").next().unwrap()).iter().flat_map(|p| &p.1).flat_map(|s| &s.0).fold(f64::MAX, |m, p| m.min(p.0));
        assert!(viewbox(&svg)[0] <= west - 6.0, "a column's line is cut off");
    }

    /// `cargo test gallery -- --ignored` also writes target/own-key.html: a chart of each mode that uses everything a
    /// unit can make its own, with its key, and charts that trip each new check, their lines listed under them.
    #[test]
    #[ignore]
    fn gallery_key() {
        let mut html = String::from("<body style='margin:8px;background:#777;font:14px sans-serif;color:#fff'>");
        let shield = "M0,0 L40,0 L40,26 L20,44 L0,26 Z M8,6 L32,6 L32,24 L20,34 L8,24 Z";
        let mut show = |title: &str, look: &str, tree: &[(usize, String)]| {
            let tree: Vec<(usize, &str)> = tree.iter().map(|u| (u.0, u.1.as_str())).collect();
            let (.., dressed) = grim_chart(&format!("legend=1&scale=40&{look}"), &tree);
            let checked = keyed(look, &tree).1;
            html += &format!("<h3>{}</h3>{dressed}<ul>{}</ul>", esc(title), checked.iter().map(|c| format!("<li>{}</li>", esc(c))).collect::<String>());
        };
        let own = |s: &str| s.to_string();
        let fantasy = [
            (0, own("folk=dwarf&icon=lord&size=army&command=1&labels=1&name=Throng of Duragrim&motto=Stone remembers&fill=custom&colour=#2a3f7e&colourname=Clan Ironhand&livery=chief&colour2=#c0392b&rim=double&charge=custom&chargecolour=#f4ecd8&pips=3&pip=rune")),
            (1, format!("folk=dwarf&icon=foot&size=regiment&sizetext=CLAN&labels=1&name=Hearthguard&deeds=Hollow Pass&emblem={shield}&emblemname=The Anvil&tag1=IX")),
            (2, format!("folk=dwarf&icon=crossbows&size=company&badge={shield}&badgename=Clan Ironhand&rim=heavy&hatch=diagonal&pips=2&pip=star&tag2=3")),
            (2, format!("folk=dwarf&icon=foot&size=company&emblem={PNG}&emblemname=Banner&livery=bend&colour2=#7a1f1f&hatch=crossed")),
            (1, own("folk=manling&icon=cavalry&size=regiment&labels=1&name=Westmark Lances&fill=custom&colour=#c9a227&colourname=Gold of the March&mirror=1&livery=perpale&colour2=#4f6fb8&hatch=upright")),
        ];
        show("Every new thing, fantasy: the key shows each and reads out a mark", "title=The Throng of Duragrim", &fantasy);
        let grim = [
            (0, own("folk=guard&icon=aquila&size=regiment&command=1&labels=1&name=Cadian 8th&motto=Death before dishonour&fill=custom&colour=#3d5a3a&colourname=8th Regiment&charge=custom&chargecolour=#f2f2e6&rim=heavy")),
            (1, format!("folk=guard&icon=infantry&size=company&sizetext=COY&labels=1&name=A Coy&emblem={shield}&emblemname=Regimental crest&badge={shield}&badgename=Cadian 8th&pips=3&pip=skull")),
            (1, own("folk=guard&icon=armour&size=company&labels=1&name=B Coy&livery=quarterly&colour2=#c9a227&hatch=crossed&rim=double&tag1=2&deeds=Tanith, Hive Tarsis")),
            (2, format!("folk=guard&icon=armour&size=platoon&emblem={PNG}&pips=1&pip=star&livery=pale&colour2=#c9a227")),
        ];
        show("Every new thing, 40k", "mode=40k&title=Taros Campaign", &grim);
        show("Every new thing, 40k, in a NATO look", "mode=40k&style=app6&title=Taros Campaign", &grim);
        // each check trips
        let faint = [
            (0, own("folk=dwarf&icon=lord&size=army&labels=1&name=Dark field&fill=custom&colour=#2a3f7e")),
            (1, own("folk=dwarf&icon=foot&size=regiment&labels=1&name=Pale charge&charge=custom&chargecolour=#c3d3ec")),
            (1, own("folk=dwarf&icon=foot&size=regiment&labels=1&name=Dark bar&fill=custom&colour=#f4ecd8&livery=fess&colour2=#1c1612")),
            (1, own("folk=dwarf&icon=foot&size=regiment&labels=1&name=Blue on blue&fill=custom&colour=#4f8fcf&livery=perpale&colour2=#5a96d0")),
            (1, own("folk=dwarf&icon=foot&size=regiment&labels=1&name=Blue and red, under 1.5 to 1&fill=custom&colour=#4f8fcf&livery=perpale&colour2=#d9503f")),
            (1, own("folk=dwarf&icon=foot&size=regiment&labels=1&name=Grey and dark red&fill=custom&colour=#202020&livery=pale&colour2=#2a1010&charge=custom&chargecolour=#f4ecd8")),
            (1, own("folk=dwarf&icon=foot&size=regiment&labels=1&name=Blue and gold, two hues&fill=custom&colour=#4f8fcf&livery=perpale&colour2=#e0b83c")),
            (1, format!("folk=dwarf&size=regiment&labels=1&name=A picture on a dark field&fill=custom&colour=#2a3f7e&emblem={PNG}")),
            (1, own("folk=dwarf&size=regiment&labels=1&name=Nothing in its frame&fill=custom&colour=#2a3f7e")),
        ];
        show("Colours too faint to read; two hues told apart above 1.5 to 1 and not under it; a picture and an empty frame, with no icon to judge", "", &faint);
        // what the reviewer's round asked of the key
        let echelons = [
            (0, own("folk=dwarf&icon=lord&size=army&labels=1&name=Throng")),
            (1, own("folk=dwarf&icon=foot&size=regiment&sizetext=CLAN&labels=1&name=Writes it out")),
            (1, own("folk=manling&icon=cavalry&size=regiment&labels=1&name=Draws the marks")),
            (1, format!("folk=dwarf&icon=foot&size=regiment&emblem={shield}")),
            (1, format!("folk=dwarf&icon=foot&size=regiment&emblem=M0,0 L40,20 L0,40 Z&badge={shield}")),
            (1, "folk=dwarf&icon=foot&size=regiment&badge=M0,0 L40,20 L0,40 Z".to_string()),
        ];
        show("An echelon both written out and drawn; two devices and two badges, unnamed, each its own entry", "", &echelons);
        show("A badge alone calls up no mark read out", "", &[(0, format!("folk=dwarf&icon=foot&size=regiment&labels=1&name=Ironguard&badge={shield}&badgename=Clan Ironhand"))]);
        show("A colour named as the mark read out is only a colour", "", &[(0, format!("folk=dwarf&icon=foot&fill=custom&colour=#c9a227&colourname={READING}"))]);
        show("In an outline look, its own colour on the paper", "style=ranger", &[(0, own("folk=dwarf&icon=lord&labels=1&name=Pale ink&fill=custom&colour=#e0e4c8")), (1, own("folk=dwarf&icon=foot&labels=1&name=Pale ink, dark charge&fill=custom&colour=#e0e4c8&charge=custom&chargecolour=#000000"))]);
        let alike = [
            (0, own("folk=guard&icon=armour&size=company&labels=1&name=Squadron")),
            (1, own("folk=guard&icon=armour&size=platoon&wargear=3 Leman Russ&mod2=tracked&labels=1&name=1 Sqn")),
            (1, own("folk=guard&icon=armour&size=platoon&wargear=3 Leman Russ&mod2=wheeled&labels=1&name=2 Sqn")),
            (1, format!("folk=guard&icon=armour&size=platoon&wargear=3 Leman Russ&mod2=wheeled&labels=1&name=3 Sqn, its own device&emblem={shield}")),
        ];
        show("Units alike that wear different marks; one with its own device is a type of its own", "mode=40k&style=app6", &alike);
        std::fs::write("target/own-key.html", html).unwrap();
    }

    /// The key explains "PERS" where the chart or the strength table says it, and only there.
    #[test]
    fn the_key_explains_pers_where_it_stands() {
        let said = |tree: &[(usize, &str)]| keyed("", tree).0.into_iter().any(|i| i.3 == MARKS[5]);
        assert!(said(&[(0, "labels=1&count=4 tanks&hqcount=12"), (1, "icon=foot")]), "in the table, as the HQ element");
        assert!(said(&[(0, "labels=1&count=100")]) && !said(&[(0, "labels=1&count=4 tanks&hqcount=12")]));
        assert!(said(&[(0, "labels=1&count=100 PERS, 4 tanks")]) && !said(&[(0, "labels=1&count=40 TROOPERS")]), "as a word");
        assert!(!said(&[(0, "count=100")]), "without labels no strength is drawn");
        assert!(!said(&[(0, "labels=1"), (1, "labels=1&relation=embedded&count=1")]), "nor beside an individual");
    }
}
