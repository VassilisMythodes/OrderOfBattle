//! The example charts and trees: each one saved as JSON, just as Save chart writes one and Open… reads
//! it. The page offers those of its own mode.

/// (mode, as `symbol::choices` names it; the heading it is listed under, if any; the chart's name; the chart as a JSON file)
pub const PRESETS: &[(&str, &str, &str, &str)] = &[
    ("", "", "3rd Middenland Halberdiers", include_str!("../presets/3rd-middenland-halberdiers.json")),
    ("", "", "Karaz-a-Karak and Karak Kadrin", include_str!("../presets/karaz-a-karak-and-karak-kadrin.json")),
    ("", "", "Grand Alliance", include_str!("../presets/grand-alliance.json")),
    ("", "Other", "Dwarf Band of Misfits", include_str!("../presets/dwarf-band-of-misfits.json")),
    ("", "Other", "Empire Veteran Mercenaries", include_str!("../presets/empire-veteran-mercenaries.json")),
    ("", "Other", "Ogre Host of Four Tribes", include_str!("../presets/ogre-host-of-four-tribes.json")),
    ("", "Other", "Norscan Raiding Fleet", include_str!("../presets/norscan-raiding-fleet.json")),
    ("", "Other", "Vampire Counts Household", include_str!("../presets/vampire-counts-household.json")),
    ("", "Other", "Skaven Warlord Clan", include_str!("../presets/skaven-warlord-clan.json")),
    ("40k", "", "Ultramarines 1st Demi-Company", include_str!("../presets/ultramarines-1st-demi-company.json")),
    ("40k", "", "Cadian 731st Infantry Regiment", include_str!("../presets/cadian-731st-infantry-regiment.json")),
    ("40k", "", "Army Group Meridian", include_str!("../presets/army-group-meridian.json")),
    ("40k", "Other", "Assassinorum Execution Force", include_str!("../presets/assassinorum-execution-force.json")),
    ("40k", "Other", "Inquisitorial Kill Team", include_str!("../presets/inquisitorial-kill-team.json")),
    ("40k", "Other", "Custodes Detachment", include_str!("../presets/custodes-detachment.json")),
    ("40k", "Other", "Death Guard Vectorium", include_str!("../presets/death-guard-vectorium.json")),
    ("40k", "Other", "Rogue Trader Expedition", include_str!("../presets/rogue-trader-expedition.json")),
    ("40k", "Other", "Hostile Ork Waaagh!", include_str!("../presets/hostile-ork-waaagh.json")),
    ("tree", "", "Dwarf Clan Copperlamp", include_str!("../presets/dwarf-clan-copperlamp.json")),
    ("tree", "", "Dwarf Clan Quernstone", include_str!("../presets/dwarf-clan-quernstone.json")),
    ("tree", "", "Noble House of Tessenau", include_str!("../presets/noble-house-of-tessenau.json")),
    ("tree-40k", "", "Rogue Trader Dynasty", include_str!("../presets/rogue-trader-dynasty.json")),
    ("tree-40k", "", "Imperial Guard Command", include_str!("../presets/imperial-guard-command.json")),
    ("tree-free", "", "Harbour Rescue Service", include_str!("../presets/harbour-rescue-service.json")),
];

#[cfg(test)]
mod tests {
    use super::PRESETS;
    use crate::art::FONT;
    use crate::packs::{pack, PACKS};
    use crate::symbol::{arrange, chart, checks, compare, dress, facing, force, lean, slug, Unit, MAX_UNITS, VIEWS};
    use crate::{lineage, symbol};
    use std::collections::{HashMap, HashSet};
    use std::iter::Peekable;
    use std::str::Chars;
    use std::sync::LazyLock;

    /// A JSON value. The page reads the files with the browser's own parser; this one turns away all that
    /// one does, as well as a key twice in one object, which the browser would read as its last.
    #[derive(Debug)]
    enum Json {
        Null,
        Bool(bool),
        Num(f64),
        Str(String),
        Arr(Vec<Json>),
        Obj(Vec<(String, Json)>),
    }

    fn blank(s: &mut Peekable<Chars>) {
        while s.next_if(|c| matches!(c, ' ' | '\t' | '\r' | '\n')).is_some() {}
    }

    /// The items of an array or an object up to `close`: comma-separated, and no comma after the last.
    fn items<T>(s: &mut Peekable<Chars>, close: char, item: impl Fn(&mut Peekable<Chars>) -> T) -> Vec<T> {
        let mut all = vec![];
        blank(s);
        if s.next_if_eq(&close).is_some() {
            return all;
        }
        loop {
            all.push(item(s));
            match s.next() {
                Some(',') => {}
                Some(c) if c == close => return all,
                c => panic!("expected a comma or {close:?}, found {c:?}"),
            }
        }
    }

    /// One JSON value and the blanks around it.
    fn value(s: &mut Peekable<Chars>) -> Json {
        blank(s);
        let v = match s.next().expect("a value") {
            '{' => {
                let pairs = items(s, '}', |s| {
                    let Json::Str(key) = value(s) else { panic!("a key that is not a string") };
                    assert_eq!(s.next(), Some(':'), "no colon after {key:?}");
                    (key, value(s))
                });
                for (i, (key, _)) in pairs.iter().enumerate() {
                    assert!(pairs[..i].iter().all(|p| &p.0 != key), "{key:?} twice in one object");
                }
                Json::Obj(pairs)
            }
            '[' => Json::Arr(items(s, ']', value)),
            '"' => {
                let mut text = String::new();
                loop {
                    match s.next().expect("a string that never ends") {
                        '"' => break,
                        '\\' => text.push(match s.next() {
                            Some('n') => '\n',
                            Some('t') => '\t',
                            Some('r') => '\r',
                            Some('b') => '\u{8}',
                            Some('f') => '\u{c}',
                            Some('u') => {
                                let hex: String = s.by_ref().take(4).collect();
                                assert!(hex.len() == 4 && hex.bytes().all(|b| b.is_ascii_hexdigit()), "a bad escape: \\u{hex}");
                                char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).expect("half of a surrogate pair, which this test does not take")
                            }
                            Some(c @ ('"' | '\\' | '/')) => c,
                            c => panic!("not an escape: {c:?}"),
                        }),
                        c if c < ' ' => panic!("a raw control character in a string"),
                        c => text.push(c),
                    }
                }
                Json::Str(text)
            }
            c @ ('-' | '0'..='9') => {
                let mut n = c.to_string();
                while let Some(d) = s.next_if(|d| d.is_ascii_digit() || "+-.eE".contains(*d)) {
                    n.push(d);
                }
                // as JSON writes a number: no leading zero, and digits on both sides of a point
                let digits = |t: &str| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit());
                let bare = n.strip_prefix('-').unwrap_or(&n);
                let (whole, exp) = bare.split_once(['e', 'E']).map_or((bare, None), |(w, e)| (w, Some(e)));
                let (int, frac) = whole.split_once('.').map_or((whole, None), |(i, f)| (i, Some(f)));
                let json = digits(int) && (int == "0" || !int.starts_with('0')) && frac.is_none_or(digits) && exp.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
                assert!(json, "not a number: {n}");
                Json::Num(n.parse().unwrap())
            }
            c => {
                let word: String = std::iter::once(c).chain(std::iter::from_fn(|| s.next_if(char::is_ascii_lowercase))).collect();
                match word.as_str() {
                    "true" => Json::Bool(true),
                    "false" => Json::Bool(false),
                    "null" => Json::Null,
                    w => panic!("not JSON: {w:?}"),
                }
            }
        };
        blank(s);
        v
    }

    fn parse(text: &str) -> Json {
        let mut s = text.chars().peekable();
        let v = value(&mut s);
        assert_eq!(s.next(), None, "more after the end of the file");
        v
    }

    fn attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
        tag.split(&format!(" {key}=\"")).nth(1)?.split('"').next()
    }

    /// index.html as the tabs of the unit charts have it, without the forms of a tree, and as the Family tree tab has it, with
    /// those in the places of the unit charts' forms.
    static PAGES: LazyLock<[String; 2]> = LazyLock::new(|| {
        let (before, rest) = include_str!("../index.html").split_once("<template id=\"tree-forms\">").unwrap();
        let (forms, after) = rest.split_once("</template>").unwrap();
        let (unit, end) = (format!("{before}{after}"), "</form>");
        let place = |html: &str, id: &str| {
            let at = html.find(&format!("<form id=\"{id}\"")).unwrap();
            at..at + html[at..].find(end).unwrap() + end.len()
        };
        let shared = |from: &str, to: &str| unit.split(from).nth(1).unwrap().split(to).next().unwrap();
        let forms = &forms.replace("<div data-shared=\"pad\"></div>", shared("<div id=\"shared-pad\">", "</details>"));
        let forms = &forms.replace("<div data-shared=\"image\"></div>", shared("id=\"shared-image\">", "</section>"));
        let tree = ["look", "mark"].iter().fold(unit.clone(), |mut page, id| {
            page.replace_range(place(&page, id), &forms[place(forms, id)]);
            page
        });
        [unit, tree]
    });

    /// The page as a mode has it.
    fn page(mode: &str) -> &'static str {
        &PAGES[usize::from(pack(mode).is_some())]
    }

    /// Every mode that the page edits charts of.
    fn modes() -> impl Iterator<Item = &'static str> {
        ["", "40k"].into_iter().chain(PACKS.iter().map(|p| p.mode))
    }

    /// Every pick-one field of a mode with its options, of a unit chart or of a tree.
    fn choices(mode: &str) -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
        if pack(mode).is_some() { lineage::choices(mode) } else { symbol::choices(mode) }
    }

    /// Each field of a mode's form `id` and its tag, as index.html writes them: its named controls, and
    /// the pickers of tiles that the page fills from `choices`, by the id of the tiles' host.
    fn form(mode: &str, id: &str) -> Vec<(&'static str, &'static str)> {
        let form = page(mode).split(&format!("<form id=\"{id}\"")).nth(1).unwrap().split("</form>").next().unwrap();
        let named = |tag: &'static str| attr(tag, "name").or_else(|| attr(tag, "id").filter(|_| attr(tag, "class") == Some("tiles")));
        form.split('<').filter_map(|t| t.split('>').next()).filter_map(|tag| Some((named(tag)?, tag))).collect()
    }

    /// The fields of a unit, or of the look, as the page keeps them once it has read the file: every key a
    /// field of the form and every value one the field takes, or the test fails, since the page would
    /// quietly drop it. Text must fit its field and be drawn with the stroke font's own letters.
    fn fields(object: &[(String, Json)], form: &[(&str, &str)], mode: &str, what: &str) -> HashMap<String, String> {
        let picks = choices(mode);
        let mut kept = HashMap::new();
        for (key, v) in object.iter().filter(|(k, _)| k != "subordinates") {
            let tag = form.iter().find(|f| f.0 == key).map(|f| f.1);
            let kind = tag.and_then(|t| attr(t, "type")).or(tag.and_then(|t| [("select", "select"), ("textarea", "text")].iter().find(|k| t.starts_with(k.0)).map(|k| k.1)));
            let text = match (picks.iter().find(|c| c.0 == key), kind, v) {
                (Some((_, ids)), _, Json::Str(id)) if tag.is_some() => {
                    assert!(ids.iter().any(|o| o.0 == id), "{what}: {key} has no {id:?}");
                    id.clone()
                }
                (None, Some("checkbox"), Json::Bool(tick)) => if *tick { "1" } else { "" }.into(),
                (None, Some("number"), Json::Num(n)) => {
                    let (min, max) = (attr(tag.unwrap(), "min").unwrap().parse().unwrap(), attr(tag.unwrap(), "max").unwrap().parse().unwrap());
                    assert!((min..=max).contains(n), "{what}: {key} {n} is outside {min} to {max}");
                    n.to_string()
                }
                (None, Some("select"), Json::Num(n)) if key == "stack" && [1.0, 2.0, 3.0, 4.0].contains(n) => n.to_string(),
                (None, Some("color"), Json::Str(c)) => {
                    assert!(c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')), "{what}: {c:?} is no colour");
                    c.clone()
                }
                (None, Some("text"), Json::Str(t)) => {
                    let most: usize = attr(tag.unwrap(), "maxlength").unwrap().parse().unwrap();
                    assert!(t.chars().count() <= most && t.trim() == t && !t.is_empty(), "{what}: {key} {t:?} is empty, padded or over {most} characters");
                    // the examples of the Family tree tab have a line break where the field takes one
                    let lines = pack(mode).is_some() && tag.unwrap().starts_with("textarea");
                    let drawn = |c: char| c == ' ' || lines && c == '\n' || FONT.iter().any(|g| g.0 == c);
                    assert!(t.chars().flat_map(char::to_uppercase).all(drawn), "{what}: {key} {t:?} has a letter the font cannot draw");
                    t.clone()
                }
                _ => panic!("{what}: the page has no field {key} that takes {v:?}"),
            };
            kept.insert(key.clone(), text);
        }
        // what the file leaves out is as the form has it at first: a box ticked, a colour or a number set
        for (name, tag) in form.iter().filter(|(name, _)| !object.iter().any(|(k, _)| k == name)) {
            let first = match attr(tag, "type") {
                Some("checkbox") if tag.contains(" checked") => Some("1"),
                Some("color" | "number") => attr(tag, "value"),
                _ => None,
            };
            kept.extend(first.map(|v| (name.to_string(), v.to_string())));
        }
        kept.retain(|_, v| !v.is_empty());
        kept
    }

    /// Lists a unit of a file and all under it, each with its depth, as the page does.
    fn flatten(unit: &Json, depth: usize, form: &[(&str, &str)], mode: &str, units: &mut Vec<(usize, HashMap<String, String>)>) {
        let Json::Obj(object) = unit else { panic!("a unit that is not an object: {unit:?}") };
        let what = format!("unit {}", units.len());
        units.push((depth, fields(object, form, mode, &what)));
        match object.iter().find(|(k, _)| k == "subordinates").map(|(_, v)| v) {
            Some(Json::Arr(under)) => under.iter().for_each(|u| flatten(u, depth + 1, form, mode, units)),
            Some(v) => panic!("{what}: subordinates that are not a list: {v:?}"),
            None => {}
        }
    }

    /// The room, in pixels, that every example is to fit at a quarter of its size, the smallest the page
    /// draws a chart: what a window some 1220 wide leaves it, the page's scrollbar and margins and the
    /// sheet's own edge taken off (17, 40 and 32). In a narrower window the sheet scrolls.
    const ROOM: f64 = 1128.0;

    /// Reads an example as the page does, its file whole and in the mode it is listed under, and hands its
    /// units to `with`, each reading the look where it has no field of its own.
    fn open<T>(mode: &str, name: &str, text: &str, with: impl FnOnce(&[Unit]) -> T) -> T {
        let Json::Obj(file) = parse(text) else { panic!("{name}: the file is not an object") };
        let get = |key: &str| file.iter().find(|(k, _)| k == key).map(|(_, v)| v);
        assert!(file.iter().all(|(k, _)| ["mode", "look", "unit"].contains(&k.as_str())), "{name}: a key the page does not read");
        let named = if mode.is_empty() { "fantasy" } else { mode };
        assert!(matches!(get("mode"), Some(Json::Str(m)) if m == named), "{name}: not a {named} chart");
        let look = match get("look") {
            Some(Json::Obj(look)) => fields(look, &form(mode, "look"), mode, &format!("{name}, look")),
            None => HashMap::new(),
            Some(v) => panic!("{name}: a look the page does not read: {v:?}"),
        };
        let mut units = vec![];
        // several top units are a list
        match get("unit").expect("a unit") {
            Json::Arr(tops) => tops.iter().for_each(|unit| flatten(unit, 0, &form(mode, "mark"), mode, &mut units)),
            unit => flatten(unit, 0, &form(mode, "mark"), mode, &mut units),
        }
        assert!(units.len() <= MAX_UNITS);
        let look = &look;
        let gets: Vec<_> = units.iter().map(|u| move |k: &str| u.1.get(k).or_else(|| look.get(k)).cloned().unwrap_or_else(|| if k == "mode" { mode.to_string() } else { String::new() })).collect();
        let list: Vec<Unit> = units.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
        with(&list)
    }

    /// Every example opens as the chart it is meant to be: its file is one the page reads whole, in the
    /// mode it is listed under, and in either view it draws a chart that fits that room at a quarter of its
    /// size, whose figures add up and whose units alike wear alike.
    #[test]
    fn examples_open_whole() {
        // every file of the folder is an example, and each is saved from the page under its own file's name
        let mut files: Vec<String> = std::fs::read_dir("presets").unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        let mut named: Vec<String> = PRESETS.iter().map(|p| format!("{}.json", slug(p.2))).collect();
        files.sort();
        named.sort();
        assert_eq!(files, named);
        let (mut wide, mut wrong) = (vec![], vec![]);
        for (mode, _, name, text) in PRESETS {
            assert_eq!(std::fs::read_to_string(format!("presets/{}.json", slug(name))).unwrap(), *text, "{name} is not its own file");
            let mut look = |list: &[Unit], _: &[Vec<usize>]| {
                let (svg, [w, h], boxes) = if pack(mode).is_some() { lineage::chart(list) } else { chart(list) };
                // the numbers drawn are all numbers: the titles may well say "infantry"
                let drawn = svg.split(['"', '(']).filter(|v| v.starts_with(|c: char| c == 'M' || c == '-' || c.is_ascii_digit()));
                assert!(w.is_finite() && h.is_finite() && boxes.len() == list.len() && drawn.clone().count() > list.len(), "{name}");
                assert!(drawn.into_iter().all(|v| !v.contains("NaN") && !v.contains("inf")), "{name}: a number that is none");
                if w / 4.0 > ROOM {
                    wide.push(format!("{name} is {w:.0} wide"));
                }
            };
            open(mode, name, text, |list| {
                assert!(list.iter().all(|u| u.1("emblem").is_empty() || !u.1("emblemname").is_empty()), "{name}: a custom icon that the key has no name for");
                if pack(mode).is_some() {
                    wrong.extend(lineage::checks(list).into_iter().map(|c| format!("{name}: {c}")));
                    (0..list.len()).for_each(|i| drop(symbol::tests::check(&lineage::card(list, i))));
                    lineage::arrange(list, |list, _| {
                        let svg = lineage::chart(list).0;
                        let strays: Vec<&str> = svg.split_once("</title>").unwrap().1.split('<').skip(1).filter(|t| !["path ", "g ", "g>", "/g>", "/svg>", "title>", "/title>"].iter().any(|s| t.starts_with(s))).collect();
                        assert!(strays.is_empty(), "{name}: {strays:?}");
                    });
                    return lineage::arrange(list, &mut look);
                }
                // every formation's figures add up, and units alike wear alike, in the whole chart, as the page checks it:
                // a view leaves out the units that are collapsed or hidden
                wrong.extend(checks(list).into_iter().map(|c| format!("{name}: {}", c.0)));
                arrange(list, &mut look);
                let gets: Vec<_> = list.iter().map(|u| move |k: &str| if k == "view" { VIEWS[0].0.to_string() } else { u.1(k) }).collect();
                arrange(&list.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect::<Vec<Unit>>(), &mut look);
            });
        }
        assert!(wide.is_empty(), "the sheet would have to scroll: {wide:?}");
        assert!(wrong.is_empty(), "examples that do not add up:\n{}", wrong.join("\n"));
    }

    /// The example trees show between them all that a tree can say: every tie, mark and status, partners
    /// on both sides of a person with children by each, groups in the theme's colours and in one that was picked, and long text.
    #[test]
    fn example_trees_show_every_tie_and_mark() {
        let (mut used, mut looks) = (HashSet::new(), HashSet::new());
        let (mut two_partners, mut alone, mut many_groups, mut picked, mut long, mut broken) = (false, false, false, false, false, false);
        for (mode, _, name, text) in PRESETS.iter().filter(|p| pack(p.0).is_some()) {
            open(mode, name, text, |list| {
                let set = |i: usize, key: &str| !list[i].1(key).is_empty();
                let up = |i| symbol::over(list, i);
                assert!(looks.insert(list[0].1("style")) && set(0, "title") && set(0, "footer"), "{name}");
                assert_eq!((0..list.len()).map(|i| list[i].1("name")).collect::<HashSet<_>>().len(), list.len(), "{name}: a person without a name, or two with one");
                let mut colours = HashMap::new();
                for i in 0..list.len() {
                    used.extend(["tie", "rank", "status"].map(|key| (key, list[i].1(key))));
                    assert!(set(i, "name") && lineage::partner(list, i) == lineage::TIES.iter().any(|t| t.2 && t.0 == list[i].1("tie")), "{name}: a partner of nobody");
                    let parents = |j: usize| up(j).is_some_and(|p| lineage::partner(list, p) && up(p) == Some(i));
                    two_partners |= (0..list.len()).filter(|&j| parents(j)).map(up).collect::<HashSet<_>>().len() > 1;
                    alone |= up(i).is_some_and(|p| !lineage::partner(list, p)) && ["", "natural", "adopted"].contains(&list[i].1("tie").as_str());
                    if list[i].1("fill") == "custom" {
                        assert!(set(i, "group") && colours.insert(list[i].1("colour"), list[i].1("group")).is_none(), "{name}: one custom colour twice");
                    }
                    long |= list[i].1("notes").matches(". ").count() > 0;
                    broken |= list[i].1("role").contains('\n');
                }
                many_groups |= lineage::groups(list).len() > 2 && colours.is_empty();
                picked |= !colours.is_empty();
            });
        }
        let all = lineage::TIES[1..].iter().map(|t| ("tie", t.0)).chain(lineage::RANKS.iter().map(|r| ("rank", *r))).chain(lineage::STATUSES.iter().map(|s| ("status", s.0)));
        let missing: Vec<_> = all.filter(|(key, id)| !used.contains(&(*key, id.to_string()))).collect();
        assert!(missing.is_empty(), "no example shows {missing:?}");
        assert_eq!([two_partners, alone, many_groups, picked, long, broken], [true; 6]);
    }

    /// Every pick-one field of every mode has its control on the page, which fills them all as it opens: a
    /// list of that name, or a picker of tiles with that id. A table with neither would stop the page dead.
    #[test]
    fn every_choice_has_a_host() {
        for mode in modes() {
            let page = [form(mode, "mark"), form(mode, "look")].concat();
            for (name, _) in choices(mode) {
                let host = page.iter().any(|(n, tag)| *n == name && (tag.starts_with("select") || attr(tag, "class") == Some("tiles")));
                assert!(host, "{mode:?} {name}: the page has no <select name=\"{name}\"> and no tiles with that id");
            }
        }
    }

    /// A link leaves out a field only where it is as its form starts, in every mode. A start that changed on the page would
    /// change every chart whose link has left the old one out.
    #[test]
    fn links_leave_out_only_what_the_forms_start_with() {
        for mode in modes() {
            let picks = choices(mode);
            for (name, tag) in [form(mode, "look"), form(mode, "mark")].concat().into_iter().filter(|f| f.0 != "mode") {
                let (kind, ids) = (attr(tag, "type"), picks.iter().filter(|p| p.0 == name).flat_map(|p| p.1.iter().map(|o| o.0)));
                // a list or tiles start at the page's own first option, else at the table's
                let own = page(mode).split(tag).nth(1).unwrap();
                let first = match kind {
                    Some("checkbox") => if tag.contains(" checked") { "1" } else { "" },
                    Some(_) => attr(tag, "value").unwrap_or_default(),
                    None if own.starts_with("><option>1<") => "1",
                    None if own.starts_with("><option value=\"\">") || own.starts_with("><label>") || own.starts_with("></textarea>") => "",
                    None => ids.clone().next().unwrap(),
                };
                let always = name == "folk" || kind == Some("checkbox") && first == "1";
                let blank = (first.is_empty() || matches!(kind, Some("checkbox" | "number"))).then_some("");
                for v in ids.chain([first, "1", "2"]).chain(blank) {
                    let left_out = lean(&format!("{name}={}", v.replace('#', "%23"))).is_empty();
                    assert_eq!(left_out, v == first && !always, "{mode:?} {name}={v}, which starts as {first:?}");
                }
            }
        }
        assert_eq!([lean("mode="), lean("mode=40k")], ["", "mode=40k"]);
    }

    /// Every element the page's code looks up is in index.html, in the form the code expects (improvement.md
    /// 3.1), on the tabs of the unit charts and on the Family tree tab. The code unwraps each lookup and the build aborts on a
    /// panic, so one missing hook is a blank page with nothing on screen.
    #[test]
    fn every_hook_is_on_the_page() {
        for mode in ["", "tree"] {
            hooks(mode);
        }
    }

    fn hooks(mode: &str) {
        let (html, lineage) = (page(mode), pack(mode).is_some());
        assert!(!html.contains("data-ready"), "the deploy takes this mark, which only the code may set, as proof that the page started");
        let tags: Vec<&str> = html.split('<').filter_map(|t| t.split('>').next()).collect();
        let tag = |id: &str| {
            let found: Vec<&str> = tags.iter().copied().filter(|t| attr(t, "id") == Some(id)).collect();
            assert_eq!(found.len(), 1, "{} elements with id {id:?}, not one", found.len());
            found[0]
        };
        for id in ["mark", "look"] {
            assert!(html.contains(&format!("<form id=\"{id}\"")) && tag(id).contains(" autocomplete=\"off\""), "no <form id=\"{id}\" autocomplete=\"off\">");
        }
        assert!(form(mode, "look").iter().any(|(n, t)| *n == "mode" && attr(t, "type") == Some("hidden")), "no hidden mode field in the look form");
        let modes = tags.iter().position(|t| attr(t, "class").is_some_and(|c| c.split(' ').any(|c| c == "modes"))).expect("no element with class modes");
        for mode in ["", "40k", "opposition", "tree"] {
            let links: Vec<usize> = tags.iter().enumerate().filter(|(_, t)| attr(t, "data-mode") == Some(mode)).map(|(i, _)| i).collect();
            assert!(links.len() == 1 && links[0] > modes && tags[links[0]].starts_with("a "), "the link to mode {mode:?} is not one <a> inside .modes");
        }
        for id in ["folk", "icon", "livery"].iter().take(if lineage { 2 } else { 3 }) {
            assert_eq!(attr(tag(id), "class"), Some("tiles"), "#{id} is not class=\"tiles\" alone");
        }
        let sheet = html.find("class=\"sheet").expect("no .sheet");
        let tree = html.find(" id=\"tree\"").expect("no #tree");
        assert!(sheet < tree && !html[sheet..tree].contains("</"), "#tree is not inside .sheet");
        let own = if lineage { &["packs", "groups"][..] } else { &["hint-count", "mismatch", "units", "icon-found"] };
        for id in ["sheets", "tree", "tree-2", "ghost", "preview", "checks", "examples", "colours", "kept-units", "own-pad-grid", "own-pad-marks", "unit-name", "message", "forces", "template", "template-levels"].iter().chain(own) {
            tag(id);
        }
        // the page's messages: read out as they come, and shown over every panel, which a manual popover alone is
        assert!(attr(tag("message"), "role") == Some("alert") && attr(tag("message"), "popover") == Some("manual"), "#message is not role=\"alert\" popover=\"manual\"");
        for id in ["wide", "tall"] {
            assert!(tag(id).starts_with("input ") && attr(tag(id), "name").is_none(), "#{id} is not an <input> without a name");
        }
        // no field of the unit's: a name would write it into links and files
        assert!(tag("parent").starts_with("select ") && attr(tag("parent"), "name").is_none(), "#parent is not a <select> without a name");
        assert!(tag("template-size").starts_with("select ") && attr(tag("template-size"), "name").is_none(), "#template-size is not a <select> without a name");
        for id in ["template-make", "add", "sibling", "individual", "partner", "twin", "cut", "left", "right", "undo", "redo", "copy-look", "paste-look", "dress-under", "clear-look", "keep-unit", "open", "add-json", "kept-open", "open-first", "open-second", "png", "chart-png", "image-choose", "image-remove"] {
            assert!(tag(id).starts_with("button "), "#{id} is not a <button>");
        }
        for id in ["svg", "chart-svg", "chart-json", "unit-json", "kept-json", "reset"] {
            assert!(tag(id).starts_with("a "), "#{id} is not an <a>: the page sets its href");
        }
        for id in ["file", "own-pad-file"] {
            assert!(tag(id).starts_with("input ") && attr(tag(id), "type") == Some("file") && tag(id).contains(" hidden"), "#{id} is not a hidden file input");
        }
        // the pad's controls, and those that choose which unit types are shown, belong to no form, so no chart, link or file carries them
        let pickers = if lineage { &[][..] } else { &["icon-category", "icon-find"] };
        for id in pickers.iter().chain(&["own-pad-to", "own-pad-paste", "own-pad-file", "own-pad-undo", "own-pad-clear", "own-pad-picture", "own-pad-trace", "own-pad-keep", "own-pad-import"]) {
            assert_eq!(attr(tag(id), "form"), Some("own-pad"), "#{id} has no form=\"own-pad\"");
        }
        assert!(tag("own-pad-paste").starts_with("textarea "), "#own-pad-paste is not a <textarea>");
        assert!(lineage || tag("icon-category").starts_with("select ") && tag("icon-find").starts_with("input "), "#icon-category is not a <select>, or #icon-find not an <input>");
        let to = html.split(" id=\"own-pad-to\"").nth(1).unwrap().split("</select>").next().unwrap();
        // a type="hidden" would keep its value when the form is reset, and the next unit picked would take the image over
        assert!(attr(tag("image"), "type") == Some("text") && attr(tag("image"), "name") == Some("image") && tag("image").contains(" hidden"), "#image is not a hidden text field");
        assert!(form(mode, "mark").iter().any(|(n, t)| *n == "imageonly" && attr(t, "type") == Some("checkbox")), "no imageonly checkbox in the form");
        // the pad draws for each field that may hold a drawing, and for no other
        let devices = symbol::DEVICES.iter().filter(|d| **d != "image" && [form(mode, "look"), form(mode, "mark")].concat().iter().any(|f| f.0 == **d));
        assert!(tag("own-pad-to").starts_with("select ") && to.matches("<option ").count() == devices.clone().count(), "#own-pad-to is not a <select> of each field that may hold a drawing");
        for device in devices {
            assert!(to.contains(&format!("value=\"{device}\"")), "#own-pad-to has no {device}");
        }
        // a button without type="button" would submit its form and reload the page
        for t in tags.iter().filter(|t| t.starts_with("button")) {
            assert_eq!(attr(t, "type"), Some("button"), "<{t}> has no type=\"button\"");
        }
        // a button that opens or closes a panel names one that is there
        for id in tags.iter().filter_map(|t| attr(t, "popovertarget")) {
            tag(id);
        }
        // the address's fragment is the chart: a link to a fragment would replace it with nothing
        for t in tags.iter().filter(|t| t.starts_with("a ")) {
            assert!(attr(t, "href").is_none_or(|h| !h.starts_with('#') || h.starts_with("#mode=")), "<{t}> links to a fragment");
        }
    }

    /// `cargo test gallery -- --ignored` also writes every example, and two of them compared, as Export SVG would, to
    /// target/examples/, to look over after changing the layout, the key or an example.
    #[test]
    #[ignore]
    fn examples_gallery() {
        std::fs::create_dir_all("target/examples").unwrap();
        for (mode, _, name, text) in PRESETS {
            let svg = open(mode, name, text, |list| match pack(mode) {
                Some(_) => lineage::arrange(list, |list, _| dress(&lineage::chart(list).0, list[0].1)),
                None => arrange(list, |list, _| dress(&chart(list).0, list[0].1)),
            });
            std::fs::write(format!("target/examples/{}.svg", slug(name)), svg).unwrap();
        }
        let [a, b] = ["Cadian 731st Infantry Regiment", "Hostile Ork Waaagh!"].map(|name| PRESETS.iter().find(|p| p.2 == name).unwrap());
        let svg = open(a.0, a.2, a.3, |a| open(b.0, b.2, b.3, |b| {
            let [first, second] = [a, b].map(|list| (force(list), arrange(list, |list, _| dress(&chart(list).0, list[0].1))));
            facing([&first.1, &second.1], [&first.0, &second.0], &compare([a, b]))
        }));
        std::fs::write("target/examples/comparison.svg", svg).unwrap();
    }
}
