//! The presets of the Family tree tab: what each one offers, and what it calls it. A new preset is one more `Pack`, and
//! needs no other code unless it brings a new kind of tie or mark, which `lineage` draws.

/// What one preset of the Family tree tab offers. Every id is one of a table that is already there.
pub struct Pack {
    /// The mode in links and files: "tree", "tree-40k", "tree-free". Never changed once published.
    pub mode: &'static str,
    /// What the page calls it: "Warhammer Fantasy".
    pub label: &'static str,
    /// The tab whose themes, letterings and crests it draws with, and whose tables are looked in first: "" or "40k".
    pub base: &'static str,
    /// (frame id, label). A new tree starts with the first.
    pub frames: &'static [(&'static str, &'static str)],
    /// (icon id, label for a person).
    pub icons: &'static [(&'static str, &'static str)],
    /// (id, label) of each of `lineage::TIES`, in the order of the list on the page, `child` the first.
    pub ties: &'static [(&'static str, &'static str)],
    /// (id, label) of each of `lineage::RANKS`.
    pub ranks: &'static [(&'static str, &'static str)],
    /// (id of an element of the tree's forms, its text or its placeholder): the captions that differ by preset.
    pub words: &'static [(&'static str, &'static str)],
}

pub const PACKS: &[Pack] = &[
    Pack {
        mode: "tree",
        label: "Warhammer Fantasy",
        base: "",
        frames: &[
            ("dwarf", "Dwarf"), ("manling", "Human"), ("highelf", "High Elf"), ("woodelf", "Wood Elf"), ("darkelf", "Dark Elf"), ("halfling", "Halfling"),
            ("orc", "Orc or Goblin"), ("ogre", "Ogre"), ("skaven", "Skaven"), ("undead", "Undead"), ("chaos", "Chaos"), ("other", "Other people"),
        ],
        icons: &[
            ("lord", "Lord"), ("highking", "High King"), ("thane", "Thane"), ("wf-bretonnian-duke", "Bretonnian Duke"), ("wf-empire-captain", "Empire Captain"),
            ("wf-prince-of-ulthuan", "Prince of Ulthuan"), ("wf-glade-lord", "Glade Lord"), ("wf-dreadlord", "Dreadlord"), ("wf-elder-of-the-moot", "Elder of the Moot"),
            ("hero", "Hero"), ("knights", "Knight"), ("officers", "Officer"), ("herald", "Herald"), ("wizard", "Wizard"), ("priest", "Priest or loremaster"),
            ("wf-warrior-priest-of-sigmar", "Warrior Priest"), ("wf-damsel-of-the-lady", "Damsel of the Lady"), ("healers", "Healer"), ("runelord", "Runelord"), ("smith", "Runesmith"),
            ("engineer", "Engineer"), ("brewmaster", "Brewmaster"), ("paymaster", "Paymaster"), ("slayers", "Slayer"), ("ancestors", "Ancestor"), ("wf-witch-hunter", "Witch Hunter"),
            ("assassins", "Assassin"), ("wf-vampire-lord", "Vampire Lord"), ("wf-master-necromancer", "Master Necromancer"), ("wf-tomb-king", "Tomb King"),
            ("wf-orc-warboss", "Orc Warboss"), ("wf-chaos-lord", "Chaos Lord"), ("wf-grey-seer", "Grey Seer"),
        ],
        ties: &[("child", "Child"), ("adopted", "Adopted or fostered child"), ("natural", "Illegitimate child"), ("sworn", "Retainer or vassal"), ("successor", "Successor, not by blood"), ("spouse", "Spouse"), ("consort", "Betrothed or consort")],
        ranks: &[("head", "Head of the house or clan"), ("heir", "Heir"), ("regent", "Regent")],
        // the forms say what fits this one
        words: &[],
    },
    Pack {
        mode: "tree-40k",
        label: "Warhammer 40,000",
        base: "40k",
        frames: &[
            ("friend", "Imperial house"), ("navy", "Imperial Navy"), ("guard", "Astra Militarum"), ("mechanicus", "Adeptus Mechanicus"), ("ministorum", "Adeptus Ministorum"),
            ("sororitas", "Adepta Sororitas"), ("astartes", "Adeptus Astartes"), ("inquisition", "Inquisition"), ("telepathica", "Astra Telepathica"), ("xenos", "Xenos"), ("chaos", "Chaos"),
        ],
        icons: &[
            ("w40-rogue-trader", "Rogue Trader"), ("w40-planetary-governor", "Planetary Governor"), ("w40-high-lords-of-terra", "High Lord of Terra"), ("aquila", "General"), ("command", "Officer"),
            ("hero", "Hero"), ("w40-officer-of-the-fleet", "Officer of the Fleet"), ("w40-chartist-captains", "Chartist Captain"), ("w40-navis-nobilite", "Navigator"),
            ("w40-questor-imperialis", "Knight pilot"), ("w40-household-troops", "Household trooper"), ("astropath", "Astropath"), ("psyker", "Sanctioned psyker"),
            ("w40-inquisitorial-rosette", "Inquisitor"), ("w40-interrogators", "Interrogator"), ("w40-vindicare-assassin", "Vindicare Assassin"), ("w40-arbites-judges", "Arbites Judge"),
            ("commissar", "Commissar"), ("priest", "Ministorum priest"), ("w40-canoness", "Canoness"), ("w40-famulous", "Sister Famulous"), ("w40-tech-priest-dominus", "Tech-Priest"),
            ("scribe", "Scribe"), ("w40-medicae-orderlies", "Medicae"), ("w40-chapter-master", "Chapter Master"), ("chaplain", "Chaplain"), ("w40-chaos-lord", "Chaos Lord"),
            ("w40-farseer", "Farseer"), ("w40-archon", "Archon"), ("w40-warboss", "Ork Warboss"), ("w40-overlord", "Necron Overlord"), ("w40-kahl", "Kâhl"),
        ],
        ties: &[("child", "Child"), ("adopted", "Adopted child"), ("natural", "Illegitimate child"), ("sworn", "Retainer or sworn servant"), ("successor", "Successor, not by blood"), ("spouse", "Spouse"), ("consort", "Consort")],
        ranks: &[("head", "Head of the house or dynasty"), ("heir", "Heir"), ("regent", "Regent")],
        words: &[
            ("word-title", "e.g. House Orvendine"), ("word-footer", "e.g. Duty outlives us"), ("word-keynames", "e.g. sworn=Household guard"), ("word-name", "e.g. Tessaly Orvendine"),
            ("word-role", "e.g. Holder of the warrant"), ("word-dates", "e.g. 871.M41 to 944.M41"), ("word-group", "House or dynasty"),
        ],
    },
    Pack {
        mode: "tree-free",
        label: "Free-form",
        base: "",
        frames: &[
            ("friend", "Rectangle"), ("giant", "Tall rectangle"), ("neutral", "Square"), ("hostile", "Diamond"), ("dwarf", "Cut corners"), ("other", "Octagon"),
            ("insectoid", "Hexagon"), ("halfling", "Pentagon"), ("unknown", "Quatrefoil"), ("telepathica", "Pointed oval"), ("ministorum", "Arch"), ("manling", "Shield"),
        ],
        icons: &[
            ("lord", "Crown"), ("hero", "Sword"), ("duelists", "Crossed swords"), ("axemen", "Axe"), ("mortuary", "Skull"), ("eagles", "Eagle"), ("wf-knights-of-the-golden-lion", "Lion"),
            ("wf-knights-of-the-black-bear", "Bear"), ("wf-knights-of-the-white-wolf", "Wolf"), ("wf-great-stag-knights", "Stag"), ("knights", "Horse"), ("dragons", "Dragon"), ("serpents", "Snake"),
            ("wf-oak-of-ages", "Tree"), ("wf-knights-of-the-blazing-sun", "Sun"), ("wf-celestial-wizard-azyr", "Moon and stars"), ("wf-knights-of-the-fiery-heart", "Burning heart"), ("wf-jewelwrights", "Gem"),
            ("w40-famulous", "Key"), ("w40-arbites-judges", "Scales"), ("priest", "Open book"), ("scribe", "Scroll and quill"), ("couriers", "Winged letter"), ("scouts", "Eye"),
            ("garrison", "Tower"), ("ship", "Ship"), ("smith", "Anvil"), ("engineer", "Cog"), ("paymaster", "Money bag"), ("brewmaster", "Tankard"), ("healers", "Hands and cross"),
        ],
        ties: &[("child", "Solid line"), ("adopted", "Dashed line"), ("natural", "Dotted line"), ("sworn", "Dash-dot line"), ("successor", "Line with crosses"), ("spouse", "Double line, beside"), ("consort", "Dashed line, beside")],
        ranks: &[("head", "First mark"), ("heir", "Second mark"), ("regent", "Third mark")],
        words: &[
            ("word-title", "e.g. The Ashcombe family"), ("word-footer", "e.g. Steady and true"), ("word-keynames", "e.g. child=Reports to"), ("word-name", "e.g. Robin Ashcombe"),
            ("word-role", "e.g. Head of Finance"), ("word-dates", "e.g. 1950 to 2020"), ("word-group", "Group"),
        ],
    },
];

/// The preset of a mode, or none for a mode that is no tree.
pub fn pack(mode: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|p| p.mode == mode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::{self, Art, Frame};
    use crate::symbol::esc;
    use crate::{imperial, lineage};
    use std::collections::HashSet;

    /// A person of a preset with one field set, as the page draws a tile.
    fn tile(pack: &Pack, key: &str, id: &str) -> String {
        lineage::render(&|k| if k == key { id.into() } else if k == "mode" { pack.mode.into() } else { String::new() })
    }

    /// The strokes of a path without where they go: they say which artwork a picture holds, wherever it stands.
    fn strokes(d: &str) -> String {
        d.chars().filter(char::is_ascii_alphabetic).collect()
    }

    /// Every id is found where the design says, the tab's tables first, and the picture holds that artwork.
    #[test]
    fn every_picture_is_the_one_looked_up() {
        for pack in PACKS {
            let (mut frames, mut icons): ([&[Frame]; 3], [&[Art]; 2]) = ([art::FRAMES, imperial::APP6, imperial::SERVICES], [art::ICONS, imperial::ICONS]);
            if pack.base == "40k" {
                frames.reverse();
                icons.reverse();
            }
            let holds = |key: &str, id: &str, paths: &[&str]| {
                let svg = tile(pack, key, id);
                let drawn: Vec<String> = svg.split(" d=\"").skip(1).map(|d| strokes(d.split('"').next().unwrap())).collect();
                assert!(paths.iter().all(|d| drawn.contains(&strokes(d))), "{} {key} {id}: another picture", pack.mode);
            };
            for (id, _) in pack.frames {
                let frame = frames.into_iter().flatten().find(|f| f.id == *id).unwrap_or_else(|| panic!("{}: no frame {id}", pack.mode));
                holds("folk", id, &[frame.d]);
                assert!(frame.d.contains('Z'), "{id}: a frame with gaps is not filled on a tree");
            }
            for (id, _) in pack.icons {
                let icon = icons.into_iter().flatten().find(|i| i.id == *id).unwrap_or_else(|| panic!("{}: no icon {id}", pack.mode));
                assert!(icon.span.is_empty(), "{id} is stretched over the frame, which not every frame has room for");
                holds("icon", id, &[icon.stroke, icon.fill].into_iter().filter(|d| !d.is_empty()).collect::<Vec<_>>());
            }
        }
    }

    #[test]
    fn every_preset_is_whole() {
        let page = include_str!("../index.html");
        let forms = page.split("<template id=\"tree-forms\">").nth(1).and_then(|p| p.split("</template>").next()).unwrap();
        let once = |what: &str, all: Vec<&str>| assert_eq!(all.iter().collect::<HashSet<_>>().len(), all.len(), "{what} twice: {all:?}");
        let modes: Vec<&str> = PACKS.iter().map(|p| p.mode).collect();
        assert!(!modes.iter().any(|m| ["", "40k", "opposition"].contains(m)), "{modes:?}");
        once("a mode", modes);
        // `lineage::describe` says this of a preset that has no word for it
        assert!(forms.contains("id=\"word-group\">House or clan<"));
        for pack in PACKS {
            for list in [pack.frames, pack.icons, pack.ties, pack.ranks, pack.words] {
                once(pack.mode, list.iter().map(|x| x.0).collect());
                once(pack.mode, list.iter().map(|x| x.1).collect());
                assert!(list.iter().all(|x| esc(x.1) == x.1 && x.1.trim() == x.1 && !x.1.is_empty()), "{list:?}");
            }
            // two lines under a tile, and no word wider than it
            for (_, label) in pack.frames.iter().chain(pack.icons) {
                assert!(label.chars().count() <= 24 && label.split(' ').all(|w| w.chars().count() <= 12), "{label} does not fit its tile");
            }
            let same = |ours: &[(&str, &str)], all: Vec<&str>| assert!(ours.len() == all.len() && ours.iter().all(|t| all.contains(&t.0)), "{}: {all:?}", pack.mode);
            same(pack.ties, lineage::TIES.iter().map(|t| t.0).collect());
            same(pack.ranks, lineage::RANKS.to_vec());
            assert_eq!(pack.ties[0].0, "child");
            for (id, text) in pack.words {
                assert_eq!(forms.matches(&format!("id=\"{id}\"")).count(), 1, "#{id}");
                let tag = forms.split(&format!("id=\"{id}\"")).nth(1).unwrap().split('<').next().unwrap();
                assert_eq!(tag.contains("placeholder="), text.starts_with("e.g. "), "#{id}: {text}");
                assert!(!tag.contains(&format!("placeholder=\"{text}\"")) && !tag.ends_with(&format!(">{text}")), "#{id} says {text} as it stands");
                if let Some(names) = text.strip_prefix("e.g. ").filter(|_| *id == "word-keynames") {
                    let named = names.split_once('=').unwrap().0;
                    assert!(pack.ties.iter().chain(pack.ranks).any(|t| t.0 == named), "{text}");
                }
            }
        }
    }

    /// Writes target/tree-tiles.html: what each preset offers, its tiles at the page's size and at twice that.
    #[test]
    #[ignore]
    fn gallery_of_presets() {
        let mut html = String::from("<!DOCTYPE html><meta charset=\"utf-8\"><title>Presets of the Family tree tab</title><style>body{margin:12px;font:12px/1.25 system-ui,sans-serif;background:#f4f4f2;color:#141414}h1{font-size:20px;margin:24px 0 4px}h2{font-size:14px;margin:12px 0 4px}.t{display:grid;grid-template-columns:repeat(auto-fill,232px);gap:8px}.t div{display:grid;grid-template-columns:96px 124px;gap:2px 8px;justify-items:center;align-items:end;text-align:center}.t svg{width:62px;height:46px}.t svg+svg{width:124px;height:92px}code{color:#666;font-size:10px}td{padding:1px 12px 1px 0}</style>");
        for pack in PACKS {
            html += &format!("<h1>{} <code>{}</code></h1>", esc(pack.label), pack.mode);
            for (heading, key, list) in [("Frames", "folk", pack.frames), ("Icons", "icon", pack.icons)] {
                html += &format!("<h2>{heading}: {}</h2><section class=\"t\">", list.len());
                for (id, label) in list {
                    let svg = tile(pack, key, id);
                    html += &format!("<div>{svg}{svg}<span>{}</span><code>{}</code></div>", esc(label), esc(id));
                }
                html += "</section>";
            }
            for (heading, list) in [("Ties", pack.ties), ("Marks", pack.ranks), ("Words that differ from the page's", pack.words)] {
                html += &format!("<h2>{heading}</h2><table>");
                for (id, text) in list {
                    html += &format!("<tr><td><code>{}</code><td>{}", esc(id), esc(text));
                }
                html += "</table>";
            }
        }
        std::fs::create_dir_all("target").unwrap();
        std::fs::write("target/tree-tiles.html", html).unwrap();
    }
}
