//! Browser glue: builds the pickers from the tables, redraws on every change, keeps the download
//! links and the address bar in step with the form and the chart, opens a chart saved as JSON,
//! offers the example charts of `presets`, and on the Opposition tab compares two charts. On the Family tree
//! tab it does all of that with a tree of persons, in forms of a tree's. All drawing lives in `symbol` and,
//! for a tree, in `lineage`.

mod art;
mod imperial;
mod lineage;
mod own;
mod packs;
mod presets;
mod symbol;
mod typefaces;

use js_sys::{Array, Object, Reflect, JSON};
use packs::{pack, Pack};
use std::cell::{Cell, LazyCell, RefCell};
use std::collections::HashMap;
use std::fmt::Write;
use std::ops::Range;
use symbol::{branch, Laid, Spot};
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, Document, DragEvent, Element, FocusOptions, FormData, HtmlCanvasElement, HtmlElement, HtmlFormElement, HtmlImageElement, HtmlTemplateElement, UrlSearchParams, Window};

/// The pad's grid: the icon's box, 72 by 48.
const PAD: [i32; 2] = [72, 48];
/// How far apart the points of the pad's grid stand, in the units of `PAD`: a click takes the nearest.
const STEP: i32 = 4;

/// What the browser keeps each picture under, ahead of the 16 hex digits of its hash.
// shortcut: pictures kept so are never cleared, as the browser cannot tell which links still name one; a "forget pictures" button if storage fills.
const PICTURES: &str = "order-of-battle-picture-";

/// The longest side a picture is shrunk to on its way in, in pixels: for the image over a unit the first of these that makes
/// it short enough for a field, and for an icon or a badge, which are drawn small, the last.
const SHRINK: [f64; 4] = [400.0, 320.0, 240.0, 160.0];

/// Where the browser keeps the marks kept for reuse.
const MARKS: &str = "order-of-battle-marks";
/// How many marks it keeps at most: a picture among them may take 64 KB, and the browser's storage
/// holds some 5 MB in all.
const MARKS_KEPT: usize = 40;

/// What the ids of the two pairs of download links start with: the mark's, then the chart's.
const LINKS: [&str; 2] = ["", "chart-"];

/// A PNG is painted at four times its export size, or as near to that as `PIXELS` pixels in all and
/// `SIDE` on a side allow: canvases that Chrome and Firefox paint on any desktop.
const SHARP: f64 = 4.0;
const PIXELS: f64 = 120e6;
const SIDE: f64 = 32767.0;

/// The chart's buttons, by their ids: each id but the last four is also what the button asks of `symbol::edit`. The page of
/// a unit chart hides `partner`, and that of a tree `twin` and `individual`.
const BUTTONS: [&str; 8] = ["add", "sibling", "twin", "cut", "individual", "partner", "left", "right"];

/// Where the browser keeps the units kept for reuse, and how many it keeps at most: each is drawn as a
/// tile whenever they change, and a file of a thousand would keep the page busy.
const KEPT: &str = "order-of-battle-units";
const KEEPS: u32 = 100;

/// How many changes Undo can take back: the states it keeps are these and the chart as it stands.
const UNDOS: usize = 50;

/// The longest packed link the page writes: past 2 MB of address, Chrome opens a blank page in its place.
const LONGEST: usize = 2_000_000;

/// What the page says of a file whose link it, or the browser, would not open.
const TOO_LARGE: &str = "This file is too large to open. If it contains images, the browser storage may be full or blocked.";

/// What the address of the Opposition tab names as its mode: ahead of the links of two charts, each packed.
const OPPOSITION: &str = "opposition";

/// What a unit of a chart saved as JSON lists the units under it as.
const UNDER: &str = "subordinates";

/// The two limits on the chart's size on the page, Max width and Max height: each the id of its field,
/// and what the sheet's style calls it.
const LIMITS: [&str; 2] = ["wide", "tall"];

/// The elements that the page's two charts are drawn in, and the name of the radio buttons in each. The second is
/// used only where both views are shown: it is the deployment chart, beside the administrative one. The Opposition tab
/// draws its two charts in them, with no buttons.
const TREES: [(&str, &str); 2] = [("tree", "unit"), ("tree-2", "unit-2")];

/// A chart as it was last drawn on the page.
struct Pane {
    tree: Element,
    /// Whether it is the deployment chart.
    deployed: bool,
    /// Its picture as it is saved, the name to save that under, and its width.
    svg: String,
    name: String,
    width: f64,
    /// Its symbols in the order of their targets, each with its depth, and the units each stands for: those hidden
    /// under it too.
    symbols: Vec<(usize, Laid)>,
    places: Vec<Vec<usize>>,
}

/// What the page keeps between events.
struct Page {
    win: Window,
    doc: Document,
    form: HtmlFormElement,
    /// The chart-wide choices: the mode itself and the look. The link holds them ahead of the first unit's
    /// own fields, and every unit reads them where it has no field of that name.
    look: HtmlFormElement,
    /// The mode as links and files name it: none for the fantasy charts, "40k", or that of a preset of the Family tree tab.
    mode: &'static str,
    /// That preset, or none on the other tabs, which have units where a tree has persons.
    tree: Option<&'static Pack>,
    /// The two charts of the Opposition tab, each as a link of one, with nothing in it until its file is opened. None on
    /// the other tabs.
    sides: Option<[String; 2]>,
    /// The chart: each unit as its depth and its fields, the fields kept as the query string the form
    /// makes of them, and every unit ahead of the units under it. A lone mark is a chart of one.
    units: RefCell<Vec<(usize, String)>>,
    /// Which unit the form is editing.
    at: Cell<usize>,
    /// The chart as last drawn, in one view or in both: its downloads are written from this. And the units of the symbol
    /// that is being dragged, if one is.
    panes: RefCell<Vec<Pane>>,
    dragged: RefCell<Vec<usize>>,
    /// The save while it waits for the changes to pause, else 0, and what runs it.
    timer: Cell<i32>,
    save: Closure<dyn FnMut()>,
    /// The chart's redraw while it waits for the typing to pause, else 0, and what runs it.
    waiting: Cell<i32>,
    redraw: Closure<dyn FnMut()>,
    /// The look last copied, as a unit's fields have it: the page's own, and never the system's clipboard.
    copied: RefCell<Option<String>>,
    /// Which button the file picker is open for: "chart", "branch" or "kept", "first" or "second" on the Opposition
    /// tab, or the picture picker's: "image" for the one over a unit, and on the pad "picture" or "trace".
    asked: Cell<&'static str>,
    /// The unit each unit is attached to, settled at the first key typed into the designation field, at the first change of
    /// the relationship, or ahead of a unit that is added or deleted, and empty until then: see `carry`.
    hosts: RefCell<Vec<Option<usize>>>,
    /// The units kept for reuse, each a file as Save unit as file writes it. The browser keeps them where it
    /// will; where it will not, they last as long as the page.
    kept: RefCell<Array>,
    /// The chart as it stood after each of its last changes, as links, each with the unit last picked while it stood so,
    /// and which of them it stands at now.
    past: RefCell<(Vec<(String, usize)>, usize)>,
    /// The pictures that those links name, each once, by its digits. Not left to the browser's storage, which can refuse one
    /// now and take it later, or be cleared.
    images: RefCell<HashMap<String, String>>,
    /// What is drawn on the pad: each shape's points on its grid, and whether it closes. While `pen` is
    /// down, the last shape takes the next point.
    pad: RefCell<Vec<(Vec<[i32; 2]>, bool)>>,
    pen: Cell<bool>,
    /// The marks kept for reuse, each a device or a picture as a field holds it.
    marks: RefCell<Vec<String>>,
    /// The picture chosen on the pad is loaded into this, and its load handler wears it or traces it.
    picture: HtmlImageElement,
}

thread_local! {
    static PAGE: Page = Page::open();
}

fn main() {
    PAGE.with(|page| {
        if let Some(sides) = &page.sides {
            page.raise();
            return page.oppose(sides);
        }
        // A link carries the whole chart in its fragment, the look first. Every unit of it passes through the
        // form once, the first unit last: the chart then shows each as the form reads it, and the first unit is the one to edit.
        // A fresh chart's link names its mode and nothing else, and its look keeps every default, the key's box ticked.
        let head = page.units.borrow()[0].1.clone();
        fill(&page.look, if head.split('&').all(|f| f.is_empty() || f.starts_with("mode=")) { "" } else { &head });
        page.behead(&mut page.units.borrow_mut());
        // reading the form lays the page out, which takes long while the tiles of every category show
        page.sift();
        let units = page.units.borrow().len();
        page.pass(0..units);
        page.fit(true);
        page.draw();
        page.keep();
        page.show(None);
        page.record(&page.now());
        page.shelve(false);
        page.ruled();
        page.raise();
        // a fragment that unpacks to nothing was a packed link, cut short or changed on its way here
        if page.win.location().hash().unwrap_or_default().get(1..).is_some_and(|link| !link.is_empty() && symbol::unpack(link).is_empty()) {
            page.say(&format!("This {0} link is incomplete or damaged, so a blank {0} was opened instead. Check that the whole link was copied.", page.noun()));
        }
    });
    // the pad's own controls lie inside the mark's form, so a change to where it goes is heard here too
    on("mark", "input", |page| {
        page.units.borrow_mut()[page.at.get()].1 = query(&page.form);
        page.soon();
        page.later();
        page.take_up();
    });
    // which unit types the tiles show is no edit of the unit, and the form does not hear of it. A person has too few to look for one
    for id in ["icon-category", "icon-find"] {
        let Some(field) = PAGE.with(|page| page.doc.get_element_by_id(id)) else { continue };
        hear(&field, "input", move |page, event| {
            event.stop_propagation();
            // what is typed is looked for in every category, and a category chosen after that narrows what was found
            if id == "icon-find" {
                page.turn("");
            }
            page.sift();
            page.doc.get_element_by_id("icon").unwrap().set_scroll_top(0);
        });
    }
    // The arrow keys take the tiles in the document's order. A chosen one that is not among those shown stands after None,
    // so from there they go to the first of those shown, or back to None.
    let tiles = PAGE.with(|page| page.doc.get_element_by_id("icon").unwrap());
    hear(&tiles, "keydown", |page, event| {
        let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>() else { return };
        let to = match key.key().as_str() {
            "ArrowRight" | "ArrowDown" => "#icon section > label:not([hidden]) > input",
            "ArrowLeft" | "ArrowUp" => "#icon > label > input",
            _ => return,
        };
        // with these the arrows are the browser's, to go back a page
        if key.alt_key() || key.ctrl_key() || key.meta_key() {
            return;
        }
        let on = key.target().and_then(|t| t.dyn_into::<Element>().ok()).is_some_and(|t| t.matches("label[hidden] > :checked").unwrap_or(false));
        if let (true, Ok(Some(tile))) = (on, page.form.query_selector(to)) {
            key.prevent_default();
            let tile: HtmlElement = tile.unchecked_into();
            let _ = tile.focus();
            tile.click();
        }
    });
    // A unit's new designation is carried to the units attached to it as it is typed, ahead of the form's own
    // handler. Who they are is settled at the first key: half a designation may be another unit's. A relationship
    // that makes it an individual, or a unit again, attaches them to no other unit either. No person is attached to another.
    for field in ["name", "relation"] {
        let Some(field) = PAGE.with(|page| page.form.elements().named_item(field).filter(|_| page.tree.is_none())) else { continue };
        hear(&field, "focus", |page, _| page.hosts.borrow_mut().clear());
        hear(&field, "input", |page, _| {
            if page.hosts.borrow().is_empty() {
                let hosts = read(&page.units.borrow(), symbol::hosts);
                *page.hosts.borrow_mut() = hosts;
            }
            page.units.borrow_mut()[page.at.get()].1 = query(&page.form);
            page.carry();
        });
    }
    on("look", "input", |page| {
        page.take_up();
        page.soon();
        page.later();
    });
    // the kept units are drawn as they would join the chart, in its look: once a setting is whole, not at every key of it
    on("look", "change", |page| page.shelve(false));
    // another tab of this page has kept or forgotten a unit or a mark: this one takes it up, or would write over it. So may
    // a page in this tab, while the browser kept this one for Back: `onpageshow` in index.html then sends the same event
    let win = PAGE.with(|page| page.win.clone());
    hear(&win, "storage", |page, event| {
        // none is named when all was cleared
        if Reflect::get(&event, &"key".into()).ok().and_then(|key| key.as_string()).is_some_and(|key| key != KEPT && key != MARKS) {
            return;
        }
        *page.kept.borrow_mut() = stored(&page.win);
        *page.marks.borrow_mut() = kept_marks(&page.win);
        page.shelve(false);
    });
    // the chart's downloads are written as they are asked for, by a click or by the menu that saves a link, and the
    // chart is saved first; ahead of the PNG's own handler, which paints what the SVG link holds. A middle click or
    // a drag takes the link with no click event, so the press of the button writes them too
    for id in ["chart-json", "chart-svg", "chart-png"] {
        for event in ["click", "contextmenu", "mousedown"] {
            on(id, event, |page| {
                page.win.clear_timeout_with_handle(page.timer.get());
                page.save();
                page.keep();
            });
        }
    }
    for (which, link) in LINKS.iter().enumerate() {
        on(&format!("{link}png"), "click", move |page| page.paint(which));
    }
    // a limit is taken once it is whole, not at every digit of it: half a number would squeeze the chart flat
    for limit in LIMITS {
        on(limit, "change", |page| page.fit(false));
    }
    for what in BUTTONS {
        on(what, "click", move |page| {
            // the symbols say which units move together, so a redraw still waiting comes first
            if page.waiting.get() != 0 {
                page.chart();
            }
            // a dimmed button does nothing at all: the address is not so much as written again
            if page.idle(what) {
                return;
            }
            if let Some(moved) = page.beside(what) {
                return page.assign(&moved);
            }
            let (from, asked) = page.asks(what);
            let hosts = read(&page.units.borrow(), symbol::hosts);
            let stop = branch(&page.units.borrow(), from);
            let gone = if what == "cut" { from..stop } else { stop..stop };
            page.part(&hosts, &gone);
            let at = symbol::edit(&mut page.units.borrow_mut(), from, asked);
            let new = page.units.borrow().len() + gone.len() - hosts.len();
            {
                let mut units = page.units.borrow_mut();
                units[at].1 = match page.tree {
                    None => fresh(&units[at].1, what),
                    // a new person starts with what the picked one has, also as a child of that one and a partner
                    Some(_) if new > 0 => lineage::fresh(&units[page.at.get()].1, what),
                    Some(_) => units[at].1.clone(),
                };
                // a new subordinate is drawn, so its parent unit is collapsed no more; nor is, on a tree, the person whose
                // partner a child is added to
                if what == "add" {
                    let person = symbol::over(&units, from).filter(|_| page.tree.is_some());
                    for up in std::iter::once(from).chain(person) {
                        units[up].1 = without(&units[up].1, &["collapsed"]);
                    }
                }
            }
            *page.hosts.borrow_mut() = symbol::shift(&hosts, gone, new);
            page.carry();
            page.changed(at);
        });
    }
    on("examples-menu", "toggle", |page| {
        if !page.doc.get_element_by_id("examples").unwrap().has_child_nodes() {
            page.examples();
        }
    });
    PAGE.with(Page::levels);
    on("template-size", "input", Page::levels);
    on("template-make", "click", Page::begin);
    on("parent", "change", |page| {
        page.assign(&[(page.at.get(), page.held("parent").parse().map_or(Spot::Top, Spot::Under))]);
    });
    for (pane, (id, _)) in TREES.into_iter().enumerate() {
        let tree = PAGE.with(|page| page.doc.get_element_by_id(id).unwrap());
        // the chart is not drawn again for this: it has not changed, and its targets keep the keyboard's place
        hear(&tree, "change", move |page, event| {
            let picked: Option<usize> = event.target().and_then(|t| t.dyn_into::<Element>().ok()?.get_attribute("value")?.parse().ok());
            if let Some(i) = picked {
                // a change still waiting to be noted is noted with the unit it was made to
                if page.timer.get() != 0 {
                    page.record(&page.now());
                }
                page.pick(i);
                let mut past = page.past.borrow_mut();
                let now = past.1;
                past.0[now].1 = i;
                drop(past);
                page.mark();
                page.able();
                page.light();
                page.show(Some(pane));
            }
        });
        hear(&tree, "dragstart", move |page, event| page.grab(pane, event.unchecked_ref()));
        // a symbol that the pointer has only just come to may take the drop without a "dragover"
        for passing in ["dragenter", "dragover", "dragleave"] {
            hear(&tree, passing, move |page, event| {
                let event: &DragEvent = event.unchecked_ref();
                let aimed = page.aimed(pane, event);
                // a browser takes a drop only where the page says so
                if let (Some(_), Some(data)) = (aimed, event.data_transfer()) {
                    event.prevent_default();
                    data.set_drop_effect("move");
                }
                page.point(pane, aimed);
            });
        }
        hear(&tree, "drop", move |page, event| {
            let aimed = page.aimed(pane, event.unchecked_ref());
            page.point(pane, None);
            if let Some((at, side)) = aimed {
                event.prevent_default();
                page.drop_on(pane, at, side);
            }
        });
        hear(&tree, "dragend", move |page, _| {
            page.dragged.take();
            page.point(pane, None);
        });
    }
    let checks = PAGE.with(|page| page.doc.get_element_by_id("checks").unwrap());
    hear(&checks, "click", |page, event| {
        let Some(i) = event.target().and_then(|t| t.dyn_into::<Element>().ok()?.get_attribute("data-override")?.parse::<usize>().ok()) else { return };
        let fields = set(&page.units.borrow()[i].1, "override", "1");
        page.units.borrow_mut()[i].1 = fields;
        page.changed(i);
    });
    on("copy-look", "click", |page| {
        *page.copied.borrow_mut() = Some(symbol::wear("", &page.units.borrow()[page.at.get()].1));
        page.able();
    });
    on("paste-look", "click", |page| {
        let copied = page.copied.borrow().clone();
        if let Some(look) = copied {
            page.restyle(&look);
        }
    });
    // the form as it starts is every field's default
    on("clear-look", "click", |page| {
        page.form.reset();
        page.restyle(&query(&page.form));
    });
    on("dress-under", "click", |page| page.dress());
    on("undo", "click", |page| page.walk(true));
    on("redo", "click", |page| page.walk(false));
    let doc = PAGE.with(|page| page.doc.clone());
    // a message lasts until the next click, key or edit: heard on the way down, before the handler that may say the next one
    for event in ["click", "input", "keydown"] {
        let heard = Closure::<dyn FnMut()>::new(|| PAGE.with(Page::hush));
        doc.add_event_listener_with_callback_and_bool(event, heard.as_ref().unchecked_ref(), true).unwrap();
        heard.forget();
    }
    hear(&doc, "keydown", |page, event| {
        let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>() else { return };
        // in a field of text or numbers the keys undo the typing, as they do anywhere
        let typing = key.target().and_then(|t| t.dyn_into::<Element>().ok()).is_some_and(|t| t.matches("input:is([type=text], [type=search], [type=number]), textarea").unwrap_or(false));
        if typing || key.alt_key() || !(key.ctrl_key() || key.meta_key()) {
            return;
        }
        // Z and Y by the code of the key, not by what it types: on a Greek or a Cyrillic layout that is no Latin letter
        let back = match key.key_code() {
            90 => !key.shift_key(),
            89 => false,
            _ => return,
        };
        key.prevent_default();
        page.walk(back);
    });
    // Save unit as file is pointed at the picked unit as it is pressed or clicked, before the browser follows it
    for event in ["click", "contextmenu", "mousedown"] {
        on("unit-json", event, |page| page.offer_unit());
    }
    on("keep-unit", "click", |page| {
        if page.kept.borrow().length() >= KEEPS {
            page.say(&format!("The library is full. It holds {KEEPS} units, Fantasy and Warhammer 40,000 together. Delete a unit in either mode to save another."));
            return;
        }
        let file = {
            let (units, at) = (page.units.borrow(), page.at.get());
            page.json(&units[at..branch(&units, at)])
        };
        page.kept.borrow().push(&file);
        page.shelve(true);
    });
    let kept = PAGE.with(|page| page.doc.get_element_by_id("kept-units").unwrap());
    hear(&kept, "click", |page, event| {
        let Some(button) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let number = |k: &str| button.get_attribute(k).and_then(|i| i.parse::<u32>().ok());
        if let Some(i) = number("data-add") {
            let (file, depth) = (page.kept.borrow().get(i), page.units.borrow()[page.unit()].0 + 1);
            page.add(page.units_of(&file, depth));
        } else if let Some(i) = number("data-forget") {
            // nothing brings a deleted unit back, and Delete stands beside Add
            if !page.win.confirm_with_message("Delete this unit from the library? This can't be undone.").unwrap_or(false) {
                return;
            }
            let rest: Array = page.kept.borrow().iter().enumerate().filter(|(j, _)| *j as u32 != i).map(|(_, file)| file).collect();
            *page.kept.borrow_mut() = rest;
            page.shelve(true);
        }
    });
    // one file picker serves the buttons that open a file, another those that take a picture, and the file goes to the one that asked
    for (picker, button, asked) in [("file", "open", "chart"), ("file", "add-json", "branch"), ("file", "kept-open", "kept"), ("file", "open-first", "first"), ("file", "open-second", "second"), ("own-pad-file", "own-pad-picture", "picture"), ("own-pad-file", "own-pad-trace", "trace"), ("own-pad-file", "image-choose", "image")] {
        on(button, "click", move |page| {
            page.asked.set(asked);
            page.doc.get_element_by_id(picker).unwrap().unchecked_into::<HtmlElement>().click();
        });
    }
    let read = Closure::<dyn FnMut(JsValue)>::new(|text: JsValue| {
        PAGE.with(|page| {
            let text = text.as_string().unwrap_or_default();
            match page.asked.get() {
                "branch" => page.graft(&text),
                "kept" => page.take(&text),
                _ => page.open_json(&text),
            }
        })
    });
    on("file", "change", move |page| {
        if let Some(file) = page.picked("file") {
            let _ = file.text().then(&read);
        }
    });

    // The drawing pad: a click adds the point of the grid nearest to it, Enter ends a line.
    let pad = PAGE.with(|page| page.doc.get_element_by_id("own-pad-grid").unwrap());
    hear(&pad, "click", |page, event| {
        let (Some(click), Ok(Some(svg))) = (event.dyn_ref::<web_sys::MouseEvent>(), page.doc.query_selector("#own-pad-grid svg")) else { return };
        let r = svg.get_bounding_client_rect();
        // the picture runs a step beyond the grid on every side
        let at = |client: i32, from: f64, size: f64, most: i32| {
            let unit = ((f64::from(client) - from) / size * f64::from(most + 2 * STEP) - f64::from(STEP)).clamp(0.0, f64::from(most));
            (unit / f64::from(STEP)).round() as i32 * STEP
        };
        if r.width() > 0.0 && r.height() > 0.0 {
            page.dot([at(click.client_x(), r.left(), r.width(), PAD[0]), at(click.client_y(), r.top(), r.height(), PAD[1])]);
        }
    });
    hear(&pad, "keydown", |page, event| {
        let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>() else { return };
        if key.key() == "Enter" {
            key.prevent_default();
            page.lift();
        }
    });
    on("own-pad-undo", "click", Page::unpoint);
    on("own-pad-clear", "click", |page| {
        if !page.pad.borrow().is_empty() {
            page.pad.borrow_mut().clear();
            page.pen.set(false);
            page.inked();
        }
    });
    // a pasted path is read as other programs write one, and worn where the pad's choice says
    on("own-pad-import", "click", |page| {
        match own::import(&page.held("own-pad-paste")) {
            Ok(device) => page.put(&device),
            Err(why) => page.say(&why),
        }
    });
    on("own-pad-file", "change", |page| {
        if let Some(file) = page.picked("own-pad-file") {
            if !["image/png", "image/jpeg", "image/webp"].contains(&file.type_().as_str()) {
                page.say("That file isn't a PNG, JPEG or WebP image.");
            } else if let Ok(url) = web_sys::Url::create_object_url_with_blob(&file) {
                page.picture.set_src(&url);
            }
        }
    });
    on("image-remove", "click", |page| page.portray(""));
    let picture = PAGE.with(|page| page.picture.clone());
    hear(&picture, "load", |page, _| page.took());
    hear(&picture, "error", |page, _| {
        let _ = web_sys::Url::revoke_object_url(&page.picture.src());
        page.say("This image couldn't be read. Try another file.");
    });
    // Save to library, on the pad: what the pad's choice holds now is kept, to be worn again on any unit
    on("own-pad-keep", "click", |page| {
        let mark = page.aim().and_then(|(field, _)| Reflect::get(&field, &"value".into()).ok()?.as_string()).unwrap_or_default();
        let why = if !wearable(&mark) {
            "There's nothing to save yet. Draw something, paste a path or choose an image first.".into()
        } else if page.marks.borrow().contains(&mark) {
            "This drawing is already in the library.".into()
        } else if page.marks.borrow().len() >= MARKS_KEPT {
            format!("The library is full ({MARKS_KEPT} drawings). Delete one to save another.")
        } else {
            page.marks.borrow_mut().push(mark);
            page.rack(true);
            return;
        };
        page.say(&why);
    });
    let rack = PAGE.with(|page| page.doc.get_element_by_id("own-pad-marks").unwrap());
    hear(&rack, "click", |page, event| {
        let Some(button) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let number = |k: &str| button.get_attribute(k).and_then(|i| i.parse::<usize>().ok());
        if let Some(i) = number("data-add") {
            let mark = page.marks.borrow().get(i).cloned();
            if let Some(mark) = mark {
                page.put(&mark);
            }
        } else if let Some(i) = number("data-forget").filter(|&i| i < page.marks.borrow().len()) {
            // nothing brings a deleted drawing back, and Delete stands beside Use
            if page.win.confirm_with_message("Delete this drawing from the library? Symbols that already use it are not affected.").unwrap_or(false) {
                page.marks.borrow_mut().remove(i);
                page.rack(true);
            }
        }
    });
    // an example, the other mode or a new chart opens at once: a change still waiting to be saved is saved first, for Back
    hear(&doc, "click", |page, event| {
        let link = event.target().and_then(|t| t.dyn_into::<Element>().ok()?.closest("#examples a, .modes a, #reset").ok()?);
        if link.is_some() {
            page.win.clear_timeout_with_handle(page.timer.get());
            page.save();
        }
    });
    // the last step: the deploy looks for this mark on the built page, as a panic anywhere above leaves a page that is
    // drawn and dead
    PAGE.with(|page| page.doc.body().unwrap().set_attribute("data-ready", "").unwrap());
}

/// A chart's link as the address holds it, unpacked, with the pictures that it names back from where this browser keeps them.
fn unpacked(win: &Window, link: &str) -> String {
    let store = win.local_storage().ok().flatten();
    symbol::unstow(&symbol::unpack(link), &|hex| store.as_ref()?.get_item(&format!("{PICTURES}{hex}")).ok().flatten())
}

/// A mode that a link or a file names, if the page has it. Any other is the fantasy charts': one from before there were modes
/// names none, and their files name "fantasy".
fn known(mode: &str) -> &'static str {
    match pack(mode) {
        Some(pack) => pack.mode,
        None if mode == "40k" => "40k",
        None => "",
    }
}

/// The mode of a file.
fn mode_of(file: &JsValue) -> &'static str {
    known(&Reflect::get(file, &"mode".into()).unwrap_or_default().as_string().unwrap_or_default())
}

/// Why a file of `mode` can't be read on a page that has a tree, or units, if it can't: the forms of the one have not the
/// fields of the other.
fn misplaced(mode: &str, tree: bool) -> Option<&'static str> {
    match (pack(mode).is_some(), tree) {
        (true, false) => Some("This file is a family tree. Open it on the Family tree tab."),
        (false, true) => Some("This file is an order of battle chart. Open it on the Fantasy or 40K tab."),
        _ => None,
    }
}

/// Writes `text` where `el` says what it is for: its placeholder, else its tooltip, else its name for a screen reader, else
/// what it holds.
fn reword(el: &Element, text: &str) {
    match ["placeholder", "title", "aria-label"].into_iter().find(|name| el.has_attribute(name)) {
        Some(name) => el.set_attribute(name, text).unwrap(),
        None => el.set_text_content(Some(text)),
    }
}

/// Puts a chart in the element it is drawn in, on its paper. The stylesheet sizes it, from its width at half size and its shape.
fn hang(tree: &Element, html: &str, [w, h]: [f64; 2], paper: &str) {
    tree.set_inner_html(html);
    tree.set_attribute("style", &format!("--half:{}px;--ratio:{};background:{paper}", w / 2.0, w / h)).unwrap();
}

/// The list that this browser keeps under `key`, or an empty one: anything but a list is none.
fn list(win: &Window, key: &str) -> Array {
    let text = win.local_storage().ok().flatten().and_then(|s| s.get_item(key).ok().flatten());
    text.and_then(|text| JSON::parse(&text).ok()).filter(Array::is_array).map_or_else(Array::new, JsCast::unchecked_into)
}

/// The marks kept in this browser, as it holds them now: a stranger's to the page as much as any file,
/// so only what a field could wear is read, and no more of it than the page keeps.
fn kept_marks(win: &Window) -> Vec<String> {
    list(win, MARKS).iter().filter_map(|m| m.as_string()).filter(|m| wearable(m)).take(MARKS_KEPT).collect()
}

/// Whether a field could wear this as a mark: a picture, or a device no longer than a field holds that
/// the engine reads something from.
fn wearable(mark: &str) -> bool {
    symbol::picture(mark).is_some() || (mark.len() <= own::MAX_LETTERS && own::parse(mark, f64::from(PAD[0]), f64::from(PAD[1])) != Default::default())
}

/// A device as the pad's shapes, if the pad could have drawn it: every point on its grid, no more of
/// them than a mark holds, written just as `device` writes them. None for anything else.
fn drawn(d: &str) -> Option<Vec<(Vec<[i32; 2]>, bool)>> {
    let mut pad: Vec<(Vec<[i32; 2]>, bool)> = vec![];
    for token in d.split(' ').filter(|t| !t.is_empty()) {
        if token == "Z" {
            pad.last_mut().filter(|s| !s.1)?.1 = true;
            continue;
        }
        let (x, y) = token.get(1..)?.split_once(',')?;
        let p = [x.parse::<i32>().ok()?, y.parse::<i32>().ok()?];
        if (0..2).any(|i| p[i] < 0 || p[i] > PAD[i] || p[i] % STEP != 0) {
            return None;
        }
        match token.as_bytes().first() {
            Some(b'M') if pad.len() < own::MAX_SUBPATHS => pad.push((vec![p], false)),
            Some(b'L') => pad.last_mut().filter(|s| !s.1)?.0.push(p),
            _ => return None,
        }
    }
    // the same letters back, or it was not the pad's: `+4`, `04`, two spaces
    (pad.iter().map(|s| s.0.len()).sum::<usize>() <= own::MAX_POINTS && device(&pad) == d).then_some(pad)
}

/// The pad's shapes as a device, as a field holds it: `Mx,y Lx,y ...`, and `Z` after each that closes.
fn device(pad: &[(Vec<[i32; 2]>, bool)]) -> String {
    let shapes: Vec<String> = pad
        .iter()
        .map(|(points, closed)| {
            let mut d: Vec<String> = points.iter().enumerate().map(|(i, p)| format!("{}{},{}", if i == 0 { 'M' } else { 'L' }, p[0], p[1])).collect();
            if *closed {
                d.push("Z".into());
            }
            d.join(" ")
        })
        .collect();
    shapes.join(" ")
}

/// The pad as a picture: a dot at each point of its grid, and what is drawn on it, solid where it
/// closes. While a shape is being drawn its first point is ringed, a click on which closes it, and
/// its last is marked, a click on which ends it.
fn ruling(pad: &[(Vec<[i32; 2]>, bool)], pen: bool) -> String {
    let [w, h] = PAD;
    let mut dots = String::new();
    for y in (0..=h).step_by(STEP as usize) {
        for x in (0..=w).step_by(STEP as usize) {
            let _ = write!(dots, "M{x},{y}L{x},{y}");
        }
    }
    let (solid, lines): (Vec<_>, Vec<_>) = pad.iter().cloned().partition(|s| s.1);
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" aria-hidden=\"true\"><path d=\"{dots}\" stroke=\"#8c8c8c\" stroke-width=\".7\" stroke-linecap=\"round\"/>\
         <path d=\"{}\" fill=\"#141414\" fill-rule=\"evenodd\" stroke=\"#141414\" stroke-width=\".6\" stroke-linejoin=\"round\"/>\
         <path d=\"{}\" fill=\"none\" stroke=\"#141414\" stroke-width=\"1.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
        -STEP,
        -STEP,
        w + 2 * STEP,
        h + 2 * STEP,
        device(&solid),
        device(&lines)
    );
    if let (true, Some((points, _))) = (pen, pad.last()) {
        if let (Some(a), Some(b)) = (points.first(), points.last()) {
            let _ = write!(svg, "<circle cx=\"{}\" cy=\"{}\" r=\"2.2\" fill=\"none\" stroke=\"#b3261e\" stroke-width=\".8\"/><circle cx=\"{}\" cy=\"{}\" r=\"1.2\" fill=\"#b3261e\"/>", a[0], a[1], b[0], b[1]);
        }
    }
    svg + "</svg>"
}

/// What the page calls a unit: its name, then its type, as the editor's heading and the library's cards
/// show it. A unit with neither is called by its whole description, as a screen reader hears it in the chart.
fn called(get: &dyn Fn(&str) -> String) -> String {
    let name: String = get("name").trim().chars().take(symbol::MAX_TEXT).collect();
    match (name.is_empty(), symbol::kind(get)) {
        // a name that is its type, or the type's first words, is said once: "Intelligence", not "Intelligence · Intelligence"
        (false, Some(kind)) if kind.to_lowercase().strip_prefix(&name.to_lowercase()).is_some_and(|rest| !rest.starts_with(char::is_alphanumeric)) => kind.into(),
        (false, Some(kind)) => format!("{name} · {kind}"),
        (false, None) => name,
        (true, Some(kind)) => kind.into(),
        (true, None) => symbol::describe(get),
    }
}

/// The tick boxes of a form, by name, each with whether it starts ticked.
fn boxes(form: &HtmlFormElement) -> Vec<(String, bool)> {
    let list = form.query_selector_all("input[type=checkbox]").unwrap();
    (0..list.length()).filter_map(|i| list.item(i)?.dyn_into::<Element>().ok()).map(|b| (b.get_attribute("name").unwrap_or_default(), b.has_attribute("checked"))).collect()
}

/// A unit's fields, or the look's, as an object in a JSON file. A JSON file takes a field it leaves out
/// for the form's default, so the empty fields are left out, and the mode, which the file names once; a
/// box is `true` when ticked, and `false` when cleared but ticked at first.
fn object(fields: &str, boxes: &[(String, bool)]) -> Object {
    let object = Object::from_entries(&UrlSearchParams::new_with_str(fields).unwrap()).unwrap();
    for key in Object::keys(&object).iter() {
        if key == "mode" || Reflect::get(&object, &key).unwrap() == "" {
            Reflect::delete_property(&object, &key).unwrap();
        }
    }
    for (name, at_first) in boxes {
        let name = JsValue::from(name);
        let ticked = Reflect::has(&object, &name).unwrap();
        if ticked || *at_first {
            Reflect::set(&object, &name, &ticked.into()).unwrap();
        }
    }
    object
}

/// An object of a JSON file as the fields of `form`, the way a unit, or the look, is kept and linked to.
/// Keys the form has no field for are left out, and the mode, which the file names. Text and numbers
/// are taken as they are, `true` ticks a box and `false` or `null` clears a field, and a box left out
/// takes its default, as every other field does.
fn fields(object: &JsValue, form: &HtmlFormElement) -> String {
    let (fields, controls) = (UrlSearchParams::new().unwrap(), form.elements());
    if object.is_object() {
        for key in Object::keys(object.unchecked_ref::<Object>()).iter() {
            let name = key.as_string().unwrap_or_default();
            let value = Reflect::get(object, &key).unwrap_or_default();
            // a file from before units stood in relations to the unit above ticked a box for an attached one
            if name == "attached" && value.as_bool() == Some(true) {
                fields.append("relation", "attached");
            }
            if name == "mode" || controls.named_item(&name).is_none() {
                continue;
            }
            let value = match (value.as_string(), value.as_f64(), value.as_bool()) {
                (Some(text), ..) => text,
                (_, Some(number), _) => number.to_string(),
                (.., Some(tick)) => if tick { "1" } else { "" }.into(),
                _ if value.is_null() => String::new(),
                _ => continue,
            };
            fields.append(&name, &value);
        }
    }
    for (name, at_first) in boxes(form) {
        if at_first && !fields.has(&name) {
            fields.append(&name, "1");
        }
    }
    fields.to_string().into()
}

/// A unit's fields, as a link keeps them, but for those of these names.
fn without(fields: &str, names: &[&str]) -> String {
    fields.split('&').filter(|f| !names.contains(&f.split('=').next().unwrap_or_default())).collect::<Vec<_>>().join("&")
}

/// The fields of a blank unit in the look of another, whose `fields` these are: its faction, affiliation and style.
fn blank(fields: &str) -> String {
    let own = fields.split('&').filter(|f| f.starts_with("folk=") || f.starts_with("standing=")).collect::<Vec<_>>().join("&");
    format!("{}&{own}&labels=1", symbol::wear("", fields))
}

/// The fields that a unit starts with once the button `what` has put it on the chart as a copy of another, whose `fields`
/// these are.
fn fresh(fields: &str, what: &str) -> String {
    match what {
        // a new subordinate goes where its parent unit goes, and is not itself attached; nor does it lay out units under it
        // as its parent unit does, or stand for several units; and under what is an individual in name only, as it is a top
        // unit, it is a unit
        "add" => without(&fields.replace("relation=embedded", "relation="), &["image", "override", "attachedto", "layout", "stacksubs", "collapsed", "stack"]),
        // an image is of one unit, and figures are overridden for one, not for a new one that starts as a copy of it
        "sibling" => without(fields, &["image", "override"]),
        // an individual starts as a hero in its unit's look, with no name yet
        "individual" => format!("{}&icon=hero&relation=embedded", blank(fields)),
        _ => fields.into(),
    }
}

/// Lists a unit of a JSON file, or each of a list of them, and all under it, the way a chart keeps them, up to
/// one more than a chart holds: that one tells a file with too many units.
fn flatten(unit: &JsValue, form: &HtmlFormElement, depth: usize, units: &mut Vec<(usize, String)>) {
    if Array::is_array(unit) {
        for unit in unit.unchecked_ref::<Array>().iter().filter(|u| !Array::is_array(u)) {
            flatten(&unit, form, depth, units);
        }
    } else if unit.is_object() && units.len() <= symbol::MAX_UNITS {
        units.push((depth, fields(unit, form)));
        flatten(&Reflect::get(unit, &UNDER.into()).unwrap_or_default(), form, depth + 1, units);
    }
}

/// Offers `values`, each once, in the fields that suggest what the `<datalist>` with this id holds. The
/// list is left alone while it stays the same, as a browser may be showing it under the field in use.
fn suggest(doc: &Document, id: &str, values: impl IntoIterator<Item = String>) {
    let mut seen: Vec<String> = vec![];
    for value in values {
        if !value.is_empty() && !seen.contains(&value) {
            seen.push(value);
        }
    }
    let html: String = seen.iter().map(|v| format!("<option value=\"{}\"></option>", symbol::esc(v))).collect();
    if let Some(list) = doc.get_element_by_id(id).filter(|l| l.inner_html() != html) {
        list.set_inner_html(&html);
    }
}

/// Runs `act` whenever `event` reaches the element with this id.
fn on(id: &str, event: &str, act: impl Fn(&Page) + 'static) {
    let heard = Closure::<dyn FnMut()>::new(move || PAGE.with(&act));
    PAGE.with(|page| page.doc.get_element_by_id(id).unwrap().add_event_listener_with_callback(event, heard.as_ref().unchecked_ref()).unwrap());
    heard.forget();
}

/// The units kept in this browser, as it holds them now. What it holds is a stranger's to the page as
/// much as any file: anything but a list is none, and no more of it is read than the page keeps.
fn stored(win: &Window) -> Array {
    let kept = list(win, KEPT);
    kept.set_length(kept.length().min(KEEPS));
    kept
}

/// Runs `act` with the event whenever `event` reaches `target`: for what needs to know the key pressed,
/// or which of many buttons was clicked.
fn hear(target: &web_sys::EventTarget, event: &str, act: impl Fn(&Page, web_sys::Event) + 'static) {
    let heard = Closure::<dyn FnMut(web_sys::Event)>::new(move |e| PAGE.with(|page| act(page, e)));
    target.add_event_listener_with_callback(event, heard.as_ref().unchecked_ref()).unwrap();
    heard.forget();
}

/// Paints `img` at `k` times its own size and saves it as the PNG `file`. Where the browser cannot paint
/// so large a canvas, it tries again with half the pixels, down to the picture's own size, and says so
/// past that. The `button` that asked is lit again either way.
fn png(img: HtmlImageElement, k: f64, file: String, button: Element) {
    let win = web_sys::window().unwrap();
    let doc = win.document().unwrap();
    let canvas: HtmlCanvasElement = doc.create_element("canvas").unwrap().unchecked_into();
    let (w, h) = ((f64::from(img.natural_width()) * k).floor(), (f64::from(img.natural_height()) * k).floor());
    canvas.set_width(w as u32);
    canvas.set_height(h as u32);
    // an SVG is drawn afresh at the size it is drawn to, so it comes out as sharp as the canvas is fine
    let ctx = canvas.get_context("2d").ok().flatten().map(JsCast::unchecked_into::<CanvasRenderingContext2d>);
    let painted = ctx.is_some_and(|ctx| ctx.draw_image_with_html_image_element_and_dw_and_dh(&img, 0.0, 0.0, w, h).is_ok());
    let saved = move |blob: Option<web_sys::Blob>| {
        match blob.and_then(|blob| web_sys::Url::create_object_url_with_blob(&blob).ok()) {
            Some(url) => {
                let a: web_sys::HtmlElement = doc.create_element("a").unwrap().unchecked_into();
                a.set_attribute("href", &url).unwrap();
                a.set_attribute("download", &file).unwrap();
                a.click();
                // the browser reads the file in its own time, so it is let go of only well after
                let forget = Closure::once_into_js(move || {
                    let _ = web_sys::Url::revoke_object_url(&url);
                });
                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(forget.unchecked_ref(), 60_000);
            }
            None if k > 1.0 => return png(img, (k * std::f64::consts::FRAC_1_SQRT_2).max(1.0), file, button),
            None => PAGE.with(|page| page.say(&format!("This {} is too large to export as PNG in this browser. Reduce the export size or export SVG instead.", page.noun()))),
        }
        button.set_attribute("aria-disabled", "false").unwrap();
    };
    if painted {
        let _ = canvas.to_blob(Closure::once_into_js(saved).unchecked_ref());
    } else {
        saved(None);
    }
}

/// A unit's fields with one of them set to `value`.
fn set(fields: &str, field: &str, value: &str) -> String {
    let fields = UrlSearchParams::new_with_str(fields).unwrap();
    fields.set(field, value);
    fields.to_string().into()
}

/// Notes a chart's link for Undo to come back to, with the unit that is picked, unless that is how the chart stood last. A
/// change made after an undo leaves nothing to redo.
fn note((links, at): &mut (Vec<(String, usize)>, usize), link: &str, picked: usize) {
    if links.get(*at).is_none_or(|now| now.0 != link) {
        links.truncate(*at + 1);
        links.push((link.into(), picked));
        if links.len() > UNDOS + 1 {
            links.remove(0);
        }
        *at = links.len() - 1;
    }
}

/// A unit's fields once it is attached to the unit named `to`, or to none.
fn attached(fields: &str, to: &str) -> String {
    set(fields, "attachedto", to)
}

/// Says that the units with these names, one or more, are attached no longer, as the units they were attached to, `hosts` of
/// them, were deleted.
fn parted(names: &[String], hosts: usize) -> String {
    let n = names.len();
    let (rest, last) = if n > 3 { (&names[..3], format!("{} more", n - 3)) } else { (&names[..n - 1], names[n - 1].clone()) };
    let all = if rest.is_empty() { last } else { format!("{} and {last}", rest.join(", ")) };
    let (are, they) = if n == 1 { ("is", "it was") } else { ("are", "they were") };
    let (unit, was) = if hosts == 1 { ("unit", "was") } else { ("units", "were") };
    format!("{all} {are} no longer attached: the {unit} {they} attached to {was} deleted.")
}

/// A unit's fields read as `render` reads them: its own, else the look's. They are parsed when the first is asked for,
/// as many a question about a large chart is answered by a few of its units, and here, not by the browser: a large chart
/// reads tens of thousands of them, and each trip to the browser takes longer than all else that is done with one.
fn reader<'a>(own: &'a str, look: &'a [(String, String)]) -> impl Fn(&str) -> String + 'a {
    let own = LazyCell::new(|| symbol::fields(own));
    move |k: &str| own.iter().chain(look).find(|f| f.0 == k).map_or(String::new(), |f| f.1.clone())
}

/// Hands `with` the units as the renderer reads them, without the look.
fn read<T>(units: &[(usize, String)], with: impl FnOnce(&[symbol::Unit]) -> T) -> T {
    read_in(units, &[], with)
}

/// Hands `with` the units as the renderer reads them, each in the `look`.
fn read_in<T>(units: &[(usize, String)], look: &[(String, String)], with: impl FnOnce(&[symbol::Unit]) -> T) -> T {
    let gets: Vec<_> = units.iter().map(|u| reader(&u.1, look)).collect();
    let list: Vec<symbol::Unit> = units.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
    with(&list)
}

/// A file's text read as JSON, or why it is not `what` saved as JSON.
fn parse(text: &str, what: &str) -> Result<JsValue, String> {
    JSON::parse(text).map_err(|e| {
        let why = e.dyn_ref::<js_sys::Error>().map_or(String::new(), |e| String::from(e.message()));
        format!("This isn't {what} file. {why}")
    })
}

/// JSON as a file has it: laid out to be read and edited.
fn pretty(value: &JsValue) -> String {
    JSON::stringify_with_replacer_and_space(value, &JsValue::NULL, &2.into()).map(String::from).unwrap_or_default()
}

/// The form as a query string: the shape a unit is kept in, and linked to.
fn query(form: &HtmlFormElement) -> String {
    UrlSearchParams::new_with_str_sequence_sequence(&FormData::new_with_form(form).unwrap()).map(|q| String::from(q.to_string())).unwrap_or_default()
}

/// Sets the form to a unit's saved fields, as a fresh page opened on a link to it has them.
fn fill(form: &HtmlFormElement, fields: &str) {
    form.reset();
    let Some(saved) = Some(fields).filter(|f| !f.is_empty()).and_then(|f| UrlSearchParams::new_with_str(f).ok()) else { return };
    // a picker's tiles, which may be hundreds, are set as one, by the tile that is its default
    let controls = form.query_selector_all(":is(input, select, textarea)[name]:not([type=radio]:not([checked]))").unwrap();
    for i in 0..controls.length() {
        let el = controls.item(i).unwrap();
        let prop = |k: &str| Reflect::get(&el, &k.into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
        let (name, kind, old) = (prop("name"), prop("type"), prop("value"));
        if kind == "checkbox" {
            let named = saved.get_all(&name).includes(&old.as_str().into(), 0);
            Reflect::set(&el, &"checked".into(), &named.into()).unwrap();
        } else if let (Some(v), "radio") = (saved.get(&name), kind.as_str()) {
            // only ever switches a tile on, so a value no tile carries leaves the default standing
            Reflect::set(&form.elements().named_item(&name).unwrap(), &"value".into(), &v.into()).unwrap();
        } else if let Some(v) = saved.get(&name).map(|v| v.replace("\r\n", "\n").replace('\r', "\n")) {
            // a field of one line takes no line break, and what held one would be lost whole
            let v = if kind == "text" { v.replace('\n', " ") } else { v };
            // a keyboard is held to a field's length, and a link or a file only here, where a stranger's
            // megabyte of notes would otherwise be kept fifty times over by Undo. Never shorter than any
            // label is drawn, so no chart draws otherwise; and a picture, in a field that may hold one, is
            // longer than any text.
            let worn = symbol::DEVICES.contains(&name.as_str()) && symbol::picture(&v).is_some();
            let most = Reflect::get(&el, &"maxLength".into()).ok().and_then(|m| m.as_f64()).filter(|m| *m >= 0.0 && !worn);
            let v: String = match most {
                Some(m) => v.chars().take((m as usize).max(symbol::MAX_LABEL)).collect(),
                None => v,
            };
            Reflect::set(&el, &"value".into(), &v.as_str().into()).unwrap();
            // a control that would not take the value (no such option, not a colour, not a number) keeps its own;
            // so does a list left with nothing chosen, as an empty value leaves one that has no empty choice
            let unchosen = Reflect::get(&el, &"selectedIndex".into()).ok().and_then(|i| i.as_f64()) == Some(-1.0);
            if unchosen || !prop("value").eq_ignore_ascii_case(&v) {
                Reflect::set(&el, &"value".into(), &old.into()).unwrap();
            }
        }
    }
}

/// Brings `el` into sight in the `pane` that it scrolls in. Only the pane is moved, never the page.
fn reveal(el: &Element, pane: &Element) {
    let (u, s) = (el.get_bounding_client_rect(), pane.get_bounding_client_rect());
    if u.left() < s.left() || u.right() > s.right() {
        pane.set_scroll_left(pane.scroll_left() + ((u.left() + u.right() - s.left() - s.right()) / 2.0) as i32);
    }
    if u.top() < s.top() || u.bottom() > s.bottom() {
        pane.set_scroll_top(pane.scroll_top() + ((u.top() + u.bottom() - s.top() - s.bottom()) / 2.0) as i32);
    }
}

/// Gives `el` the keyboard, and scrolls nothing.
fn focus_on(el: Element) {
    let still = FocusOptions::new();
    still.set_prevent_scroll(true);
    let _ = el.unchecked_into::<HtmlElement>().focus_with_options(&still);
}

impl Page {
    fn open() -> Page {
        let win = web_sys::window().unwrap();
        let doc = win.document().unwrap();
        // the pictures a link names come back before any unit is read
        let link = unpacked(&win, win.location().hash().unwrap_or_default().get(1..).unwrap_or_default());
        let mode = |link: &str| UrlSearchParams::new_with_str(link).ok().and_then(|q| q.get("mode")).unwrap_or_default();
        let sides = (mode(&link) == OPPOSITION).then(|| {
            let charts = UrlSearchParams::new_with_str(&link).unwrap().get_all("chart");
            [0, 1].map(|k| format!("chart={}", charts.get(k).as_string().unwrap_or_default()))
        });
        let mode = match &sides {
            // the page speaks of Warhammer 40,000 if either chart is of it
            Some(sides) if sides.iter().any(|side| mode(&unpacked(&win, side)) == "40k") => "40k",
            Some(_) => "",
            None => known(&mode(&link)),
        };
        let tree = pack(mode);
        let (root, by_id) = (doc.document_element().unwrap(), |id: &str| doc.get_element_by_id(id).unwrap());
        if tree.is_some() {
            // the forms of a tree and a person take the places of those of a chart and a unit, before anything looks for one
            let forms = by_id("tree-forms").unchecked_into::<HtmlTemplateElement>().content();
            // the drawing pad and the Image section are the same in both
            for part in ["pad", "image"] {
                forms.query_selector(&format!("[data-shared={part}]")).unwrap().unwrap().replace_with_with_node_1(&by_id(&format!("shared-{part}"))).unwrap();
            }
            for id in ["look", "mark"] {
                let form = forms.query_selector(&format!("#{id}")).unwrap().unwrap();
                by_id(id).replace_with_with_node_1(&form).unwrap();
            }
        }
        let [form, look] = ["mark", "look"].map(|id| by_id(id).unchecked_into::<HtmlFormElement>());
        let tab = match tree {
            Some(_) => "tree",
            None if sides.is_some() => OPPOSITION,
            None => mode,
        };
        doc.query_selector(&format!(".modes [data-mode='{tab}']")).unwrap().unwrap().set_attribute("aria-current", "page").unwrap();
        root.toggle_attribute_with_force("data-opposed", sides.is_some()).unwrap();
        root.toggle_attribute_with_force("data-tree", tree.is_some()).unwrap();
        if !mode.is_empty() {
            // the mode survives every reset of the look, and a new chart is of the same
            look.query_selector("[name=mode]").unwrap().unwrap().set_attribute("value", mode).unwrap();
            by_id("reset").set_attribute("href", &format!("#mode={mode}")).unwrap();
        }
        // what the page says otherwise of Warhammer 40,000, then of a tree
        let grim = tree.map_or(mode, |pack| pack.base) == "40k";
        for words in [grim.then_some("data-g"), tree.map(|_| "data-t")].into_iter().flatten() {
            let swaps = doc.query_selector_all(&format!("[{words}]")).unwrap();
            for i in 0..swaps.length() {
                let el: Element = swaps.item(i).unwrap().unchecked_into();
                reword(&el, &el.get_attribute(words).unwrap_or_default());
            }
        }
        if grim {
            root.set_attribute("class", "grim").unwrap();
            doc.set_title("Order of Battle: Warhammer 40,000 charts");
        }
        if let Some(own) = tree {
            doc.set_title("Order of Battle: Family tree");
            for (id, text) in own.words {
                reword(&by_id(id), text);
            }
            let link = |p: &Pack| format!("<a href=\"#mode={}\"{}>{}</a>", p.mode, if p.mode == mode { " aria-current=\"page\"" } else { "" }, symbol::esc(p.label));
            by_id("packs").set_inner_html(&packs::PACKS.iter().map(link).collect::<String>());
        }

        if sides.is_some() {
            doc.set_title("Order of Battle: Opposition");
        }

        // Fill the pickers from the renderer's own tables: a <select> gets options, anything else gets picture tiles.
        let (choices, render): (_, fn(&dyn Fn(&str) -> String) -> String) = if tree.is_some() { (lineage::choices(mode), lineage::render) } else { (symbol::choices(mode), symbol::render) };
        for (name, items) in choices {
            let select = doc.query_selector(&format!("select[name={name}]")).unwrap();
            let host = select.clone().or_else(|| doc.get_element_by_id(name)).unwrap();
            let groups = symbol::groups(mode, name);
            let (mut html, mut checked) = (String::new(), if host.child_element_count() == 0 { " checked" } else { "" });
            for (id, label) in items {
                // a group of tiles is a section under its heading; the first end tag has none to end, and ends nothing
                if let Some((.., category, heading)) = groups.iter().find(|g| g.0 == id) {
                    let (category, heading) = (symbol::esc(category), symbol::esc(heading));
                    let _ = write!(html, "</section><section data-category=\"{category}\">");
                    html += &if heading.is_empty() { format!("<h3 class=\"category\">{category}</h3>") } else { format!("<h3><span class=\"category\">{category} · </span>{heading}</h3>") };
                }
                let label = symbol::esc(label);
                html += &if select.is_some() {
                    format!("<option value=\"{id}\">{label}</option>")
                } else {
                    // the picture only repeats the caption under it, so screen readers are told to skip it
                    let tile = |k: &str| if k == name { id.into() } else if k == "mode" { mode.into() } else { String::new() };
                    let svg = render(&tile).replacen("<svg ", "<svg aria-hidden=\"true\" ", 1);
                    format!("<label><input type=\"radio\" name=\"{name}\" value=\"{id}\"{}>{svg}<span>{label}</span></label>", std::mem::take(&mut checked))
                };
            }
            host.insert_adjacent_html("beforeend", &html).unwrap();
            // a template starts with one of the same echelons: a company at first, which both modes have
            if name == "size" {
                by_id("template-size").set_inner_html(&html.replace("\"company\"", "\"company\" selected"));
            }
        }
        // the categories of the unit types, in their sections, the first to start with
        let (mut html, mut last) = (String::new(), ("", ""));
        for (_, section, category, _) in symbol::groups(mode, "icon") {
            if *section != last.0 {
                let _ = write!(html, "</optgroup><optgroup label=\"{}\">", symbol::esc(section));
            }
            if *category != last.1 {
                let _ = write!(html, "<option{}>{}</option>", if last.1.is_empty() { " selected" } else { "" }, symbol::esc(category));
            }
            last = (section, category);
        }
        if let Some(list) = doc.get_element_by_id("icon-category") {
            list.insert_adjacent_html("beforeend", &html).unwrap();
        }

        let kept = stored(&win);
        let marks = kept_marks(&win);

        Page {
            copied: RefCell::default(),
            hosts: RefCell::default(),
            asked: Cell::new("chart"),
            kept: RefCell::new(kept),
            past: RefCell::default(),
            images: RefCell::default(),
            pad: RefCell::default(),
            pen: Cell::new(false),
            marks: RefCell::new(marks),
            picture: HtmlImageElement::new().unwrap(),
            units: RefCell::new(symbol::from_link(&link)),
            at: Cell::new(0),
            panes: RefCell::default(),
            dragged: RefCell::default(),
            timer: Cell::new(0),
            save: Closure::new(|| PAGE.with(Page::save)),
            waiting: Cell::new(0),
            redraw: Closure::new(|| PAGE.with(Page::chart)),
            win,
            doc,
            form,
            look,
            mode,
            tree,
            sides,
        }
    }

    /// What the page calls what is drawn on it.
    fn noun(&self) -> &'static str {
        if self.tree.is_some() { "tree" } else { "chart" }
    }

    /// Puts unit `i` of the chart into the form, to be edited there.
    fn pick(&self, i: usize) {
        self.pass(i..i + 1);
    }

    /// Passes units of the chart through the form, the first of them last, which stays there to be edited: the form does
    /// not take every field just as a link may have it, and its reading is the one that is drawn.
    fn pass(&self, units: Range<usize>) {
        self.at.set(units.start);
        self.hosts.borrow_mut().clear();
        // Chrome lays the page out whenever a form with a text area is read, so all but the first unit pass through a copy
        // of the form that is not on the page
        let copy = (units.len() > 1).then(|| self.form.clone_node_with_deep(true).unwrap().unchecked_into::<HtmlFormElement>());
        for (n, unit) in self.units.borrow_mut()[units].iter_mut().enumerate().rev() {
            let form = copy.as_ref().filter(|_| n > 0).unwrap_or(&self.form);
            fill(form, &unit.1);
            unit.1 = query(form);
        }
        // the tiles show the category that the unit's own type is in, unless they show what was found, and that type in it
        if let (Ok(Some(own)), true) = (self.form.query_selector("#icon section:has(:checked)"), self.held("icon-find").trim().is_empty()) {
            self.turn(&own.get_attribute("data-category").unwrap_or_default());
        }
        // the keyboard's place among the tiles goes with its tile, if that is no longer shown
        let keyed = self.doc.active_element().is_some_and(|e| matches!(e.closest("#icon label"), Ok(Some(_))));
        self.sift();
        if let (Ok(Some(chosen)), Some(tiles)) = (self.form.query_selector("#icon :checked"), self.doc.get_element_by_id("icon")) {
            reveal(&chosen, &tiles);
            if keyed {
                focus_on(chosen);
            }
        }
        self.take_up();
    }

    /// Turns the list of the unit types' categories to `category`, or to all of them with none.
    fn turn(&self, category: &str) {
        Reflect::set(&self.doc.get_element_by_id("icon-category").unwrap(), &"value".into(), &category.into()).unwrap();
    }

    /// The file chosen in the picker `id`, which is emptied, so that the same file, once mended, can be chosen again.
    fn picked(&self, id: &str) -> Option<web_sys::File> {
        let input: web_sys::HtmlInputElement = self.doc.get_element_by_id(id)?.unchecked_into();
        let file = input.files()?.get(0);
        input.set_value("");
        file
    }

    /// What the field `id` holds.
    fn held(&self, id: &str) -> String {
        self.doc.get_element_by_id(id).and_then(|e| Reflect::get(&e, &"value".into()).ok()?.as_string()).unwrap_or_default()
    }

    /// Shows the unit types of the category chosen that have the words typed: see `symbol::sift`. A person's icons are all shown.
    fn sift(&self) {
        if self.tree.is_some() {
            return;
        }
        let find = self.held("icon-find");
        let shown = symbol::sift(self.mode, &self.held("icon-category"), &find);
        let tiles = self.form.query_selector_all("#icon section > label").unwrap();
        for (i, shown) in shown.iter().enumerate() {
            tiles.item(i as u32).unwrap().unchecked_into::<Element>().toggle_attribute_with_force("hidden", !shown).unwrap();
        }
        let found = match shown.into_iter().filter(|shown| *shown).count() {
            _ if find.trim().is_empty() => String::new(),
            0 => "No unit types match.".into(),
            1 => "1 unit type matches.".into(),
            n => format!("{n} unit types match."),
        };
        // a screen reader reads it out each time it is written
        let count = self.doc.get_element_by_id("icon-found").unwrap();
        if count.text_content().as_deref() != Some(&*found) {
            count.set_text_content(Some(&found));
        }
    }

    fn draw(&self) {
        self.mark();
        self.chart();
    }

    /// Shows a change to the chart's units, with unit `at` picked, and saves it.
    fn changed(&self, at: usize) {
        self.pick(at);
        self.draw();
        self.show(None);
        self.later();
    }

    /// Draws the mark at once and the chart a moment after the last key, as `later` saves it: on a large
    /// chart or a slow device, keys come faster than the chart can be drawn.
    fn soon(&self) {
        self.mark();
        self.win.clear_timeout_with_handle(self.waiting.get());
        self.waiting.set(self.win.set_timeout_with_callback_and_timeout_and_arguments_0(self.redraw.as_ref().unchecked_ref(), 120).unwrap_or(0));
    }

    /// Draws the mark in the form, and readies its downloads.
    fn mark(&self) {
        let (data, look) = (FormData::new_with_form(&self.form).unwrap(), FormData::new_with_form(&self.look).unwrap());
        let get = |k: &str| data.get(k).as_string().or_else(|| look.get(k).as_string()).unwrap_or_default();
        let (svg, name, words) = match self.tree {
            // a person's colour is that of their group, which the tree has to say
            Some(_) => {
                // of the others only the groups and the colours count, and their images take long to read
                let at = self.at.get();
                let units: Vec<_> = self.units.borrow().iter().enumerate().map(|(i, u)| (u.0, if i == at { u.1.clone() } else { without(&u.1, symbol::DEVICES) })).collect();
                (read_in(&units, &self.settings(), |list| lineage::card(list, at)), lineage::called(&get), lineage::called(&get))
            }
            None => (symbol::render(&get), called(&get), symbol::describe(&get)),
        };
        let preview = self.doc.get_element_by_id("preview").unwrap();
        preview.set_inner_html(&svg);
        preview.set_attribute("style", &format!("background:{}", symbol::paper(&get))).unwrap();
        if let Some(heading) = self.doc.get_element_by_id("unit-name") {
            heading.set_text_content(Some(&name));
        }
        self.export(0, &symbol::dress(&svg, &get), &symbol::slug(&words));
    }

    /// Writes each unit's designation, as it now is, into the units attached to it, among `hosts`. One that is cleared to be
    /// typed again leaves the last there was.
    fn carry(&self) {
        let hosts = self.hosts.borrow();
        if hosts.iter().all(Option::is_none) {
            return;
        }
        let addresses = read(&self.units.borrow(), |list| symbol::addresses(list, &hosts));
        for (unit, to) in self.units.borrow_mut().iter_mut().zip(addresses).filter(|(_, to)| !to.is_empty()) {
            unit.1 = attached(&unit.1, &to);
        }
    }

    /// Ends the attachment of each unit that is attached to one of the units `gone`, which are about to be deleted, and says
    /// which these are. `hosts` are the units that each unit is attached to.
    fn part(&self, hosts: &[Option<usize>], gone: &Range<usize>) {
        let look = self.settings();
        let (mut names, mut to) = (vec![], vec![]);
        for (i, unit) in self.units.borrow_mut().iter_mut().enumerate().filter(|(i, _)| !gone.contains(i)) {
            if let Some(host) = hosts[i].filter(|host| gone.contains(host)) {
                names.push(symbol::who(&reader(&unit.1, &look)));
                unit.1 = attached(&unit.1, "");
                if !to.contains(&host) {
                    to.push(host);
                }
            }
        }
        if !names.is_empty() {
            self.say(&parted(&names, to.len()));
        }
    }

    /// The chart settings as `reader` takes them.
    fn settings(&self) -> Vec<(String, String)> {
        symbol::fields(&query(&self.look))
    }

    /// Draws the chart in its view, and offers its units and its colours in the fields that take one.
    fn chart(&self) {
        self.win.clear_timeout_with_handle(self.waiting.replace(0));
        // the keyboard's place in a chart, or in the list of issues, goes with the elements drawn before
        let focus = self.doc.active_element().and_then(|e| e.closest("#tree, #tree-2, #checks").ok()?);
        let units = self.units.borrow();
        let look = self.settings();
        let gets: Vec<_> = units.iter().map(|u| reader(&u.1, &look)).collect();
        let list: Vec<symbol::Unit> = units.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
        suggest(&self.doc, "colours", list.iter().flat_map(|u| symbol::worn(u.1)));
        // what does not add up is listed under the chart, and a chart that adds up lists nothing; what a unit can be told
        // to override is marked on the chart as well
        let problems = if self.tree.is_some() {
            suggest(&self.doc, "groups", lineage::groups(&list));
            lineage::checks(&list).into_iter().map(|issue| (issue, None)).collect()
        } else {
            suggest(&self.doc, "units", symbol::calls(&list).into_iter().enumerate().filter(|(i, _)| !symbol::embedded(&list, *i)).map(|(_, call)| call));
            symbol::checks(&list)
        };
        let flagged: Vec<usize> = problems.iter().filter_map(|p| p.1).collect();
        let view = reader("", &look)("view");
        let both = view == symbol::VIEWS[1].0;
        self.panes.borrow_mut().clear();
        // a drag that is under way was of a symbol that is gone
        self.dragged.take();
        for view in [Some(view.as_str()), both.then_some(symbol::VIEWS[0].0)].into_iter().flatten() {
            let gets: Vec<_> = list.iter().map(|u| move |k: &str| if k == "view" { view.to_string() } else { u.1(k) }).collect();
            let list: Vec<symbol::Unit> = list.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
            if self.tree.is_some() {
                lineage::arrange(&list, |list, places| self.lay(list, places, &flagged));
            } else {
                symbol::arrange(&list, |list, places| self.lay(list, places, &flagged));
            }
        }
        self.doc.get_element_by_id("sheets").unwrap().toggle_attribute_with_force("data-both", both).unwrap();
        if !both {
            self.doc.get_element_by_id(TREES[1].0).unwrap().set_inner_html("");
        }
        self.light();
        let heading = format!("<p>{} {} to check</p>", problems.len(), if problems.len() == 1 { "issue" } else { "issues" });
        let button = |i: usize| format!(" <button type=\"button\" data-override=\"{i}\">Override</button>");
        let problems: String = problems.iter().map(|p| format!("<li>{}{}</li>", symbol::esc(&p.0), p.1.map(button).unwrap_or_default())).collect();
        self.doc.get_element_by_id("checks").unwrap().set_inner_html(&if problems.is_empty() { String::new() } else { format!("{heading}<ul>{problems}</ul>") });
        self.able();
        if let Some(was) = focus {
            let panes = self.panes.borrow();
            let tree = &panes.iter().find(|pane| pane.tree == was).unwrap_or(&panes[0]).tree;
            if let Ok(Some(unit)) = tree.query_selector("input:checked, [data-holds] input") {
                focus_on(unit);
            }
        }
    }

    /// Lays out the symbols of one of the chart's views, the places given being those of the units each stands for in
    /// the chart as it is kept, with a target over each to pick the first of them by, and marks those that stand for a
    /// unit that is `flagged`. The downloads are written only when asked for: a large chart's files are too much to write
    /// afresh at every change.
    fn lay(&self, list: &[symbol::Unit], places: &[Vec<usize>], flagged: &[usize]) {
        let tree = self.tree.is_some();
        let (svg, [w, h], boxes) = if tree { lineage::chart(list) } else { symbol::chart(list) };
        let mut panes = self.panes.borrow_mut();
        let (id, group) = TREES[panes.len()];
        // The targets lie behind the picture, which lets a click through to them, so the one picked shows behind its mark.
        // They are read out in the chart's order, each with its level, or an individual with its unit: the picture says no
        // more, and is skipped. A symbol that stands for several units says how many, and is lit while the form edits one it hides.
        let (mut html, mut symbols) = (String::new(), vec![]);
        for (i, b) in boxes.iter().enumerate() {
            let mut units = places[i][..list[i].1("alike").parse().unwrap_or(1)].to_vec();
            units.sort();
            symbols.push((list[i].0, Laid { rect: *b, individual: symbol::embedded(list, i), units }));
            let more = match places[i].len() - 1 {
                _ if !tree => list[i].1("units").parse::<usize>().ok().filter(|n| *n > 1).map_or(String::new(), |n| format!("{n} units")),
                0 => String::new(),
                1 => "1 person hidden".into(),
                n => format!("{n} persons hidden"),
            };
            let flag = places[i].iter().any(|at| flagged.contains(at));
            let place = match symbol::over(list, i).filter(|_| symbol::embedded(list, i)) {
                _ if tree => lineage::seat(list, i),
                Some(unit) => format!("individual in {}", Some(list[unit].1("name")).filter(|name| !name.trim().is_empty()).unwrap_or_else(|| called(list[unit].1))),
                None => format!("level {}", list[i].0 + 1),
            };
            let _ = write!(
                html,
                "<label draggable=\"true\" style=\"left:{}%;top:{}%;width:{}%;height:{}%\"{}{}><input type=\"radio\" name=\"{group}\" value=\"{}\" aria-label=\"{}, {}{}{}{}\"></label>",
                b[0] / w * 100.0,
                b[1] / h * 100.0,
                b[2] / w * 100.0,
                b[3] / h * 100.0,
                // the cards of a tree stand too near one another for "12 persons hidden"
                if more.is_empty() { String::new() } else { format!(" data-units=\"{}\"", more.replace(" persons", "").replace(" person", "")) },
                if flag { " data-flag" } else { "" },
                places[i][0],
                symbol::esc(&if tree { lineage::describe(list[i].1) } else { symbol::describe(list[i].1) }),
                symbol::esc(&place),
                if more.is_empty() { String::new() } else { format!(", {more}") },
                if symbol::picture(&list[i].1("image")).is_some() { ", with image" } else { "" },
                if flag { ", check total" } else { "" }
            );
        }
        let sheet = self.doc.get_element_by_id(id).unwrap();
        hang(&sheet, &(html + &svg.replacen("<svg ", "<svg aria-hidden=\"true\" ", 1)), [w, h], symbol::paper(list[0].1));
        let words = if tree { lineage::describe_chart(list) } else { symbol::describe_chart(list) };
        let (svg, name) = (symbol::dress(&svg, list[0].1), symbol::slug(&words));
        panes.push(Pane { tree: sheet, deployed: list[0].1("view") == symbol::VIEWS[0].0, svg, name, width: w, symbols, places: places.to_vec() });
    }

    /// Takes the look's fields off the head of a chart's link, where they stand ahead of the first unit's own, which stay.
    fn behead(&self, units: &mut [(usize, String)]) -> String {
        let (controls, head) = (self.look.elements(), std::mem::take(&mut units[0].1));
        let (look, own): (Vec<_>, Vec<_>) = head.split('&').partition(|f| controls.named_item(f.split('=').next().unwrap_or_default()).is_some());
        units[0].1 = own.join("&");
        look.join("&")
    }

    /// Draws the charts of the Opposition tab side by side, as each file has its chart, and once there are two lists how
    /// their forces compare, on the page and in the picture that is exported.
    fn oppose(&self, sides: &[String; 2]) {
        let links = sides.each_ref().map(|side| unpacked(&self.win, side));
        let charts = links.each_ref().map(|link| {
            let mut units = symbol::from_link(link);
            // a field that a file leaves out is as the forms start, but for the mode: a link that names none is a fantasy
            // chart's, also beside one of Warhammer 40,000
            let look = self.behead(&mut units);
            (units, symbol::fields(&[look, "mode=".into(), query(&self.look), query(&self.form)].join("&")))
        });
        let gets = charts.each_ref().map(|(units, look)| units.iter().map(|u| reader(&u.1, look)).collect::<Vec<_>>());
        let lists: [Vec<symbol::Unit>; 2] = [0, 1].map(|k| charts[k].0.iter().zip(&gets[k]).map(|(u, get)| (u.0, get as _)).collect());
        let (names, heads) = (lists.each_ref().map(|list| symbol::force(list)), self.doc.query_selector_all("#forces thead th").unwrap());
        let mut pictures = vec![];
        for k in [0, 1] {
            if links[k].is_empty() {
                if sides[k] != "chart=" {
                    self.say("This link is incomplete or damaged, so a chart is missing. Check that the whole link was copied.");
                }
                continue;
            }
            heads.item(k as u32).unwrap().set_text_content(Some(&names[k]));
            symbol::arrange(&lists[k], |list, _| {
                let (svg, size, _) = symbol::chart(list);
                let tree = self.doc.get_element_by_id(TREES[k].0).unwrap();
                hang(&tree, &svg, size, symbol::paper(list[0].1));
                tree.set_attribute("role", "img").unwrap();
                tree.set_attribute("aria-label", &symbol::describe_chart(list)).unwrap();
                pictures.push(symbol::dress(&svg, list[0].1));
            });
        }
        self.doc.get_element_by_id("sheets").unwrap().toggle_attribute_with_force("data-both", true).unwrap();
        // a chart too wide for its sheet is first seen at its middle, where its title is
        for sheet in TREES.map(|(id, _)| self.doc.get_element_by_id(id).unwrap().parent_element().unwrap()) {
            sheet.set_scroll_left((sheet.scroll_width() - sheet.client_width()) / 2);
        }
        if let ([first, second], [a, b]) = (&pictures[..], &names) {
            let rows = symbol::compare([&lists[0], &lists[1]]);
            let html: String = rows.iter().map(|(what, [a, b])| format!("<tr><td>{}</td><th scope=\"row\">{}</th><td>{}</td></tr>", symbol::esc(a), symbol::esc(what), symbol::esc(b))).collect();
            self.doc.query_selector("#forces tbody").unwrap().unwrap().set_inner_html(&html);
            self.export(1, &symbol::facing([first, second], [a, b], &rows), &symbol::slug(&format!("{a} and {b}")));
        }
    }

    /// Lights the picked unit on every chart shown: its symbol, or the one that it is hidden under.
    fn light(&self) {
        for pane in self.panes.borrow().iter() {
            let targets = pane.tree.children();
            for (i, units) in pane.places.iter().enumerate() {
                let label = targets.item(i as u32).unwrap();
                let input: web_sys::HtmlInputElement = label.first_element_child().unwrap().unchecked_into();
                input.set_checked(units[0] == self.at.get());
                label.toggle_attribute_with_force("data-holds", units[1..].contains(&self.at.get())).unwrap();
            }
        }
    }

    /// Starts to drag the symbol whose target on chart `pane` `event` comes from, and picks its unit. What follows the
    /// pointer is that chart's own picture, cut to that symbol.
    fn grab(&self, pane: usize, event: &DragEvent) {
        let label = event.target().and_then(|t| t.dyn_into::<Element>().ok());
        let input = label.as_ref().and_then(|label| label.first_element_child()?.dyn_into::<HtmlElement>().ok());
        let (Some(label), Some(input), Some(data)) = (label, input, event.data_transfer()) else { return };
        let unit = input.get_attribute("value").and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
        let symbol = self.panes.borrow().get(pane).and_then(|pane| {
            let symbol = pane.symbols.iter().find(|(_, symbol)| symbol.units.contains(&unit))?;
            Some((symbol.1.units.clone(), symbol.1.rect, pane.svg.clone()))
        });
        let Some((units, [x, y, w, h], picture)) = symbol else { return };
        // not the label: Firefox takes no click on one that is far from where the button went down
        input.click();
        *self.dragged.borrow_mut() = units;
        data.set_effect_allowed("move");
        // Firefox starts no drag that carries nothing; no text field takes a type of the page's own
        let _ = data.set_data("application/x-unit", "unit");
        let (ghost, own) = (self.doc.get_element_by_id("ghost").unwrap(), label.get_bounding_client_rect());
        ghost.set_inner_html(&picture);
        let svg = ghost.first_element_child().unwrap();
        // the boxes are measured from the picture's corner, which is not where its own measure starts
        let corner: Vec<f64> = svg.get_attribute("viewBox").unwrap().split(' ').map(|v| v.parse().unwrap()).collect();
        for (name, value) in [("viewBox", format!("{} {} {w} {h}", corner[0] + x, corner[1] + y)), ("width", own.width().to_string()), ("height", own.height().to_string())] {
            svg.set_attribute(name, &value).unwrap();
        }
        data.set_drag_image(&ghost, event.client_x() - own.left() as i32, event.client_y() - own.top() as i32);
    }

    /// Where the dragged units would go if they were dropped at `event` on chart `pane`, which need not be the chart they
    /// were dragged on: see `symbol::aim`. On the deployment chart units are only attached to one another, and an individual
    /// only goes into a unit, also where the chart hides it. On a tree one that is dropped beside a partner is a child of that
    /// couple, and a partner that is dropped beside a person is a partner of that one.
    fn aimed(&self, pane: usize, event: &DragEvent) -> Option<(usize, &'static str)> {
        let (moved, panes) = (self.dragged.borrow(), self.panes.borrow());
        let (first, pane) = (moved.first()?, panes.get(pane)?);
        let individual = panes.iter().flat_map(|pane| &pane.symbols).any(|(_, symbol)| symbol.individual && symbol.units.contains(first));
        let all = pane.tree.get_bounding_client_rect();
        let scale = pane.width / all.width();
        let at = ((f64::from(event.client_x()) - all.left()) * scale, (f64::from(event.client_y()) - all.top()) * scale);
        let aim = |onto: bool| symbol::aim(&pane.symbols, &moved, at, onto);
        let aimed = aim(pane.deployed || individual)?;
        let partners = |list: &[symbol::Unit]| [*first, pane.symbols[aimed.0].1.units[0]].into_iter().any(|i| lineage::partner(list, i));
        if self.tree.is_some() && read(&self.units.borrow(), partners) { aim(true) } else { Some(aimed) }
    }

    /// Shows where the dragged units would go on chart `pane`, for the stylesheet to draw.
    fn point(&self, pane: usize, aimed: Option<(usize, &str)>) {
        if let Some(was) = self.doc.query_selector("[data-drop]").unwrap() {
            was.remove_attribute("data-drop").unwrap();
        }
        if let Some((at, side)) = aimed {
            self.panes.borrow()[pane].tree.children().item(at as u32).unwrap().set_attribute("data-drop", side).unwrap();
        }
    }

    /// Moves the dragged units to where they were dropped on chart `pane`: under its symbol `at`, or on a side of it. On
    /// the deployment chart they are attached there.
    fn drop_on(&self, pane: usize, at: usize, side: &str) {
        let (moved, (to, deployed)) = (self.dragged.take(), {
            let pane = &self.panes.borrow()[pane];
            (pane.symbols[at].1.units.clone(), pane.deployed)
        });
        if !deployed {
            let spots = symbol::spots(&self.units.borrow(), &moved, &to, side);
            return self.assign(&spots);
        }
        let said = read(&self.units.borrow(), |list| symbol::attach(list, &moved, &to));
        match said {
            Err(why) => return self.say(why),
            Ok(said) => {
                for (i, to) in said {
                    let unit = &mut self.units.borrow_mut()[i].1;
                    *unit = attached(unit, &to);
                }
            }
        }
        self.changed(moved[0]);
    }

    /// Lists the echelons under the one chosen for a template, each with how many of it go under each unit above.
    fn levels(&self) {
        let levels = symbol::levels(self.mode, &self.held("template-size"));
        let field = |(id, label, n): &(&str, &str, usize)| format!("<label>{} <input type=\"number\" data-size=\"{id}\" min=\"0\" step=\"1\" value=\"{n}\"></label>", symbol::esc(label));
        self.doc.get_element_by_id("template-levels").unwrap().set_inner_html(&levels.iter().map(field).collect::<String>());
    }

    /// Fills the chart from the template: its first unit, at the echelon chosen, and blank units in its look under it.
    fn begin(&self) {
        // an undo can bring a larger chart back behind the open panel, and a browser without popovers shows the panel under any chart
        if self.units.borrow().len() > 1 {
            return self.say("A template can only be used on a chart with one unit. Choose New chart first.");
        }
        let (mut sizes, mut counts) = (vec![self.held("template-size")], vec![1]);
        let fields = self.doc.query_selector_all("#template-levels input").unwrap();
        for i in 0..fields.length() {
            let field: web_sys::HtmlInputElement = fields.item(i).unwrap().unchecked_into();
            sizes.push(field.get_attribute("data-size").unwrap_or_default());
            // a field that is empty, or holds a number below nought, is none
            counts.push(field.value().parse::<f64>().unwrap_or(0.0) as usize);
        }
        let Some(units) = symbol::template(&counts) else {
            return self.say(&format!("This template has more than {0} units. A chart can hold {0}.", symbol::MAX_UNITS));
        };
        let first = self.units.borrow()[0].1.clone();
        // the first unit is collapsed no more, so that those under it are drawn
        let (first, blank) = (without(&first, &["collapsed"]), blank(&first));
        let units: Vec<_> = units.into_iter().map(|(depth, level)| (depth, set(if depth == 0 { &first } else { &blank }, "size", &sizes[level]))).collect();
        let all = 0..units.len();
        *self.units.borrow_mut() = units;
        self.pass(all);
        self.draw();
        self.show(None);
        self.later();
        // the button that opened the panel is gone, so the keyboard goes to the chart
        let _ = self.doc.get_element_by_id("template").unwrap().unchecked_into::<HtmlElement>().hide_popover();
        if let Ok(Some(unit)) = self.doc.query_selector("#tree input:checked") {
            focus_on(unit);
        }
    }

    /// The picked unit, or the unit a picked individual is in: what is added goes under it.
    fn unit(&self) -> usize {
        let at = self.at.get();
        read(&self.units.borrow(), |list| symbol::over(list, at).filter(|_| symbol::embedded(list, at))).unwrap_or(at)
    }

    /// What one of the chart's buttons asks of `symbol::edit`, and of which unit. A child of a person with partners is one of
    /// that person and the last of them.
    fn asks<'a>(&self, what: &'a str) -> (usize, &'a str) {
        let at = self.at.get();
        let last = |list: &[symbol::Unit]| symbol::under(list, at).filter(|&i| lineage::partner(list, i)).last();
        match what {
            "add" if self.tree.is_some() => (read(&self.units.borrow(), last).unwrap_or(at), "add"),
            "partner" if self.tree.is_some() => (at, "add"),
            "add" | "individual" => (self.unit(), "add"),
            _ => (at, what),
        }
    }

    /// What Move left and Move right move, and where to, if they can: the units of the picked unit's symbol, past those of
    /// the symbol beside it, as if it were dragged there. An individual, or a unit whose symbol is not on the administrative
    /// chart, goes past the next one of the chart as it is kept. A person goes where `lineage::sideways` says.
    fn beside(&self, what: &str) -> Option<Vec<(usize, Spot)>> {
        let to = match what {
            "left" => Spot::Before,
            "right" => Spot::After,
            _ => return None,
        };
        let (at, left, units, panes) = (self.at.get(), what == "left", self.units.borrow(), self.panes.borrow());
        if self.tree.is_some() {
            return read(&units, |list| lineage::sideways(list, at, left));
        }
        if let Some(symbols) = panes.iter().find(|pane| !pane.deployed).map(|pane| &pane.symbols) {
            if let Some(i) = symbols.iter().position(|(_, symbol)| !symbol.individual && symbol.units.contains(&at)) {
                let beside = symbol::neighbour(symbols, i, left, |j| symbols[j].1.individual)?;
                return Some(symbol::spots(&units, &symbols[i].1.units, &symbols[beside].1.units, what));
            }
        }
        let beside = read(&units, |list| symbol::neighbour(list, at, left, |j| symbol::embedded(list, j)));
        beside.map(|beside| vec![(at, to(beside))])
    }

    /// Whether one of the chart's buttons would do nothing for the picked unit: found by trying it on
    /// a copy of the chart's shape.
    fn idle(&self, what: &str) -> bool {
        if ["left", "right"].contains(&what) {
            return self.beside(what).is_none();
        }
        // a partner has no partners, and no siblings on the tree
        if ["sibling", "partner"].contains(&what) && self.tree.is_some() && read(&self.units.borrow(), |list| lineage::partner(list, self.at.get())) {
            return true;
        }
        let mut tried: Vec<(usize, ())> = self.units.borrow().iter().map(|u| (u.0, ())).collect();
        let (units, (from, asked)) = (tried.len(), self.asks(what));
        symbol::edit(&mut tried, from, asked) == from && tried.len() == units
    }

    /// Marks each of the chart's buttons that would do nothing for the picked unit: it is dimmed, and a
    /// screen reader calls it unavailable. It still takes the keyboard, so nobody's place is lost. Lists the
    /// units that the picked one can be moved under as well, and says what its strength comes to.
    fn able(&self) {
        let (units, at, past) = (self.units.borrow(), self.at.get(), self.past.borrow());
        let others = [("image-remove", self.held("image").is_empty()), ("paste-look", self.copied.borrow().is_none()), ("dress-under", branch(&units, at) == at + 1), ("undo", past.1 == 0), ("redo", past.1 + 1 >= past.0.len())];
        for (what, idle) in BUTTONS.map(|what| (what, self.idle(what))).into_iter().chain(others) {
            self.doc.get_element_by_id(what).unwrap().set_attribute("aria-disabled", if idle { "true" } else { "false" }).unwrap();
        }
        // each is set in by its level; the list is left alone while it stays the same, as a browser may be showing it
        let (up, own, look) = (symbol::over(&units, at), at..branch(&units, at), self.settings());
        // what its figures come to, under the field for its strength, and what in them does not match, beside its override
        if self.tree.is_none() {
            let (hint, odd) = read_in(&units[own.clone()], &look, symbol::figures);
            self.doc.get_element_by_id("hint-count").unwrap().set_text_content(Some(if hint.is_empty() { "Leave blank on a formation to total its subordinate units." } else { &hint }));
            self.doc.get_element_by_id("mismatch").unwrap().set_inner_html(&odd.iter().map(|what| format!("<p>{}.</p>", symbol::esc(what))).collect::<String>());
        }
        // what each is called, and which are individuals, as no unit goes under one: read only if there are others to offer
        let others = LazyCell::new(|| read(&units, |list| match self.tree {
            // under a partner go the children of that couple, so the list says whose partner it is
            Some(_) => ((0..list.len()).map(|i| lineage::called(list[i].1) + &if lineage::partner(list, i) { format!(", {}", lineage::seat(list, i)) } else { String::new() }).collect(), vec![false; list.len()]),
            None => (symbol::calls(list), (0..list.len()).map(|i| symbol::embedded(list, i)).collect::<Vec<_>>()),
        }));
        let option = |i: usize| {
            let name = if others.0[i].is_empty() { called(&reader(&units[i].1, &look)) } else { others.0[i].clone() };
            format!("<option value=\"{i}\"{}>{}{}</option>", if up == Some(i) { " selected=\"\"" } else { "" }, "\u{2003}".repeat(units[i].0), symbol::esc(&name))
        };
        let html: String = std::iter::once(format!("<option value=\"\">None (top {})</option>", if self.tree.is_some() { "person" } else { "unit" })).chain((0..units.len()).filter(|i| !own.contains(i) && !others.1[*i]).map(option)).collect();
        let parent = self.doc.get_element_by_id("parent").unwrap();
        if parent.inner_html() != html {
            parent.set_inner_html(&html);
        }
        Reflect::set(&parent, &"value".into(), &up.map_or(String::new(), |up| up.to_string()).into()).unwrap();
        Reflect::set(&parent, &"disabled".into(), &(own.len() == units.len()).into()).unwrap();
    }

    /// Moves units, each with all under it, to their spots. The picked unit stays picked, and every unit stays attached to
    /// the unit it was attached to: none is moved where that can't be, see `symbol::reassign`.
    fn assign(&self, moved: &[(usize, Spot)]) {
        let order = read(&self.units.borrow(), |list| symbol::reassign(list, moved));
        let order = match order {
            Ok(order) => order,
            Err(why) => {
                // the list of parent units goes back to the one there is
                self.able();
                return self.say(&why);
            }
        };
        let at = order.iter().position(|o| o.1 == self.at.get()).unwrap();
        let fields = |i: usize| self.units.borrow()[i].1.clone();
        let units = order.into_iter().map(|(depth, i, to)| (depth, if to.is_empty() { fields(i) } else { attached(&fields(i), &to) })).collect();
        *self.units.borrow_mut() = units;
        self.changed(at);
    }

    /// Dresses the picked unit in a look, as a unit's fields hold it, and draws it so. The form is set by
    /// the page, which no field hears, so the unit is read back from it and drawn here.
    fn restyle(&self, look: &str) {
        let at = self.at.get();
        let fields = symbol::wear(&self.units.borrow()[at].1, look);
        self.units.borrow_mut()[at].1 = fields;
        self.pick(at);
        self.draw();
        self.later();
    }

    /// Dresses every unit under the picked one in its look, once: a change to it later reaches none of them.
    fn dress(&self) {
        let at = self.at.get();
        let end = {
            let mut units = self.units.borrow_mut();
            let (look, end) = (symbol::wear("", &units[at].1), branch(&units, at));
            for unit in &mut units[at + 1..end] {
                unit.1 = symbol::wear(&unit.1, &look);
            }
            end
        };
        // each passes through the form, as a link's units do: else picking one later would write its fields
        // in the form's order, a change of nothing that Undo would take back first
        self.pass(at..end);
        self.draw();
        self.later();
    }

    /// Brings the picked unit into sight on every chart that is wider or taller than the sheet it lies on, but for the
    /// one that it was picked on.
    fn show(&self, but: Option<usize>) {
        for (_, pane) in self.panes.borrow().iter().enumerate().filter(|(i, _)| Some(*i) != but) {
            if let (Ok(Some(unit)), Some(sheet)) = (pane.tree.query_selector(":is(:checked, [data-holds])"), pane.tree.parent_element()) {
                reveal(&unit, &sheet);
            }
        }
    }

    /// Holds the chart on the page to the limits in the Max width and Max height fields: the sheet takes
    /// each as a length of its style, and the stylesheet sizes the sheet and the chart by them. The limits
    /// belong to this screen and not to the chart, so the browser keeps them and no link or file does:
    /// `kept` fills the fields with them as the page opens.
    fn fit(&self, kept: bool) {
        let store = self.win.local_storage().ok().flatten();
        let mut limits = String::new();
        for limit in LIMITS {
            let field: web_sys::HtmlInputElement = self.doc.get_element_by_id(limit).unwrap().unchecked_into();
            // a browser that keeps nothing for a page still takes the limits, for as long as the page is open
            if let Some(store) = &store {
                let key = format!("order-of-battle-{limit}");
                if kept {
                    field.set_value(&store.get_item(&key).ok().flatten().unwrap_or_default());
                } else {
                    let _ = store.set_item(&key, &field.value());
                }
            }
            // the field gives a number or nothing, and nothing, like nought, is no limit
            if let Some(px) = field.value().parse::<f64>().ok().filter(|px| *px > 0.0) {
                let _ = write!(limits, "--{limit}:{px}px;");
            }
        }
        self.doc.get_element_by_id("sheets").unwrap().set_attribute("style", &limits).unwrap();
    }

    /// Points the chart's download links at the chart as last drawn, both views in one picture where both are shown.
    fn keep(&self) {
        let (units, panes) = (self.units.borrow(), self.panes.borrow());
        if let [first, ..] = &panes[..] {
            let look = self.settings();
            let top = reader(&units[0].1, &look);
            let both = panes.get(1).map(|second| symbol::dress(&symbol::pair([&first.svg, &second.svg], ["Administrative chart", symbol::VIEWS[0].1], &top), &top));
            self.export(1, both.as_ref().unwrap_or(&first.svg), &first.name);
            self.offer("chart-json", &self.json(&units), &first.name);
        }
        self.offer_unit();
    }

    /// The field the pad's work goes into, as its choice names it, and whether it is the look's: the
    /// picked unit's icon or badge, or the chart's crest. None while the page has no such field.
    fn aim(&self) -> Option<(Element, bool)> {
        let to = self.held("own-pad-to");
        let crest = to == "crestown";
        Some((if crest { &self.look } else { &self.form }.elements().named_item(&to)?, crest))
    }

    /// Puts a device or a picture into the field the pad's choice names, and draws it so. A field set by
    /// the page fires nothing, so this does what typing into it would.
    fn put(&self, worn: &str) {
        let Some((field, crest)) = self.aim() else { return };
        let _ = Reflect::set(&field, &"value".into(), &worn.into());
        if crest {
            // the chart wears its own crest, where the Crest list offers it
            if let Ok(Some(own)) = self.look.query_selector("select[name=crest] option[value=own]") {
                let _ = Reflect::set(&own, &"selected".into(), &true.into());
            }
            self.draw();
            self.shelve(false);
        } else {
            self.units.borrow_mut()[self.at.get()].1 = query(&self.form);
            self.draw();
        }
        self.later();
        // what the pad did not draw it does not hold, so that its next step cannot write over it
        self.take_up();
    }

    /// Puts an image over the picked unit or person, or with none takes away the one there is.
    fn portray(&self, image: &str) {
        let _ = Reflect::set(&self.doc.get_element_by_id("image").unwrap(), &"value".into(), &image.into());
        self.units.borrow_mut()[self.at.get()].1 = query(&self.form);
        self.draw();
        self.later();
    }

    /// Takes up on the pad what the field its choice names holds, if that is a device the pad could
    /// have drawn, and else leaves the pad empty: so a step on the pad never writes over a picture, a
    /// pasted path or another unit's mark. What the pad itself wrote it holds already, and keeps its pen.
    fn take_up(&self) {
        let held = self.aim().and_then(|(field, _)| Reflect::get(&field, &"value".into()).ok()?.as_string()).unwrap_or_default();
        let shapes = drawn(&held).unwrap_or_default();
        if *self.pad.borrow() != shapes {
            *self.pad.borrow_mut() = shapes;
            self.pen.set(false);
            self.ruled();
        }
    }

    /// Adds a point to the pad: to the shape being drawn, closing it on its first point and ending it on
    /// its last, or else as the first of a new one. A mark holds only so many.
    fn dot(&self, p: [i32; 2]) {
        let full = {
            let mut pad = self.pad.borrow_mut();
            let room = pad.iter().map(|s| s.0.len()).sum::<usize>() < own::MAX_POINTS;
            let shapes = pad.len();
            match pad.last_mut() {
                Some((points, closed)) if self.pen.get() => {
                    if points.len() >= 3 && points.first() == Some(&p) {
                        *closed = true;
                        self.pen.set(false);
                    } else if points.last() == Some(&p) {
                        // a single point is no line yet
                        self.pen.set(points.len() < 2);
                    } else if room {
                        points.push(p);
                    } else {
                        return self.full();
                    }
                    false
                }
                _ if room && shapes < own::MAX_SUBPATHS => {
                    pad.push((vec![p], false));
                    self.pen.set(true);
                    false
                }
                _ => true,
            }
        };
        if full {
            return self.full();
        }
        self.inked();
    }

    /// Shows a message on the page, where the browser's own alert would stop it: over every panel, read out
    /// once by a screen reader, and kept until the next click or edit. A second in the same step joins the first.
    fn say(&self, text: &str) {
        let Some(region) = self.doc.get_element_by_id("message") else { return };
        let had = region.text_content().unwrap_or_default();
        self.raise();
        // a drag clears no message, so the save after it may find the same one still there
        if !had.ends_with(text) {
            region.set_text_content(Some(&if had.is_empty() { text.into() } else { format!("{had} {text}") }));
        }
    }

    /// Clears the message. The region stays open and empty, so a screen reader hears the next one.
    fn hush(&self) {
        if let Some(region) = self.doc.get_element_by_id("message").filter(|r| r.has_child_nodes()) {
            region.set_text_content(None);
        }
    }

    /// Opens the message's region, or brings it above a panel opened since. A browser without popovers
    /// shows it where it lies in the page, under the chart.
    fn raise(&self) {
        if let Some(region) = self.doc.get_element_by_id("message") {
            let region: &web_sys::HtmlElement = region.unchecked_ref();
            let _ = region.hide_popover();
            let _ = region.show_popover();
        }
    }

    /// Says that the pad holds no more.
    fn full(&self) {
        self.say(&format!("A drawing can have up to {} points in {} shapes.", own::MAX_POINTS, own::MAX_SUBPATHS));
    }

    /// Ends the line being drawn on the pad, as Enter does: a single point is dropped.
    fn lift(&self) {
        if self.pen.replace(false) {
            let mut pad = self.pad.borrow_mut();
            if pad.last().is_some_and(|s| s.0.len() < 2) {
                pad.pop();
            }
            drop(pad);
            self.inked();
        }
    }

    /// Takes back the pad's last step: a closed shape opens again, else its last point goes.
    fn unpoint(&self) {
        {
            let mut pad = self.pad.borrow_mut();
            let Some((points, closed)) = pad.last_mut() else { return };
            if *closed {
                *closed = false;
            } else {
                points.pop();
            }
            let empty = points.is_empty();
            if empty {
                pad.pop();
            }
            self.pen.set(!empty);
        }
        self.inked();
    }

    /// Draws the pad as it stands.
    fn ruled(&self) {
        if let Some(grid) = self.doc.get_element_by_id("own-pad-grid") {
            grid.set_inner_html(&ruling(&self.pad.borrow(), self.pen.get()));
        }
    }

    /// Draws the pad afresh, and wears what it holds where its choice says.
    fn inked(&self) {
        self.ruled();
        let d = device(&self.pad.borrow());
        self.put(&d);
    }

    /// Puts the picture just loaded over the picked unit, or wears it or traces it into a device on the pad, as the button
    /// asked; or says why not.
    fn took(&self) {
        let _ = web_sys::Url::revoke_object_url(&self.picture.src());
        let (image, mut worn) = (self.asked.get() == "image", Err(String::new()));
        for &most in if image { &SHRINK[..] } else { &SHRINK[3..] } {
            worn = worn.or_else(|_| self.shrunk(most));
        }
        match worn {
            Ok(worn) if image => self.portray(&worn),
            Ok(worn) => self.put(&worn),
            Err(why) => self.say(&why),
        }
    }

    /// The picture just loaded, shrunk to `most` pixels on its longest side, as a field holds it, or traced into a device.
    fn shrunk(&self, most: f64) -> Result<String, String> {
        let img = &self.picture;
        let (w, h) = (f64::from(img.natural_width()), f64::from(img.natural_height()));
        let k = (most / w.max(h).max(1.0)).min(1.0);
        let (w, h) = ((w * k).round().max(1.0), (h * k).round().max(1.0));
        let unread = |_: JsValue| String::from("This image couldn't be read. Try another file.");
        let canvas: HtmlCanvasElement = self.doc.create_element("canvas").map_err(unread)?.unchecked_into();
        canvas.set_width(w as u32);
        canvas.set_height(h as u32);
        let ctx: CanvasRenderingContext2d = canvas.get_context("2d").and_then(|ctx| ctx.ok_or(JsValue::NULL)).map_err(unread)?.unchecked_into();
        // at its default, Chrome leaves a large photo with jagged edges
        let _ = Reflect::set(&ctx, &"imageSmoothingQuality".into(), &"high".into());
        ctx.draw_image_with_html_image_element_and_dw_and_dh(img, 0.0, 0.0, w, h).map_err(unread)?;
        if self.asked.get() == "trace" {
            return own::trace(&ctx.get_image_data(0.0, 0.0, w, h).map_err(unread)?.data(), w as usize, h as usize);
        }
        // WebP, which a browser that cannot write it gives as PNG; JPEG where that is too long, on white, as a clear ground
        // would come out black
        let written = |kind: &str| canvas.to_data_url_with_type(kind).ok().filter(|url| symbol::picture(url).is_some());
        let jpeg = || {
            let _ = ctx.set_global_composite_operation("destination-over");
            ctx.set_fill_style_str("white");
            ctx.fill_rect(0.0, 0.0, w, h);
            written("image/jpeg")
        };
        written("image/webp").or_else(jpeg).ok_or_else(|| "That image is too detailed to embed, even scaled down. Try a simpler one.".into())
    }

    /// Keeps the kept marks in the browser, if asked and if it will, and shows them: a tile for each, a
    /// unit of the chart's look wearing it as its icon, to be worn again or forgotten.
    fn rack(&self, store: bool) {
        let marks = self.marks.borrow();
        if store {
            let (storage, list) = (self.win.local_storage().ok().flatten(), marks.iter().map(|m| JsValue::from(m.as_str())).collect::<Array>());
            if storage.is_none_or(|s| JSON::stringify(&list).and_then(|text| s.set_item(MARKS, &String::from(text))).is_err()) {
                self.say("Browser storage is full or blocked. Changes to your saved drawings will be lost when this page closes.");
            }
        }
        let look = self.settings();
        let look = reader("", &look);
        let mut html = String::new();
        for (i, mark) in marks.iter().enumerate() {
            let get = |k: &str| if k == "emblem" { mark.clone() } else { look(k) };
            let svg = if self.tree.is_some() { lineage::render(&get) } else { symbol::render(&get) };
            let svg = svg.replacen("<svg ", &format!("<svg aria-hidden=\"true\" style=\"background:{}\" ", symbol::paper(&get)), 1);
            let n = i + 1;
            let _ = write!(
                html,
                "<span>{svg}<span><button type=\"button\" form=\"own-pad\" data-add=\"{i}\" aria-label=\"Use saved drawing {n}\">Use</button><button type=\"button\" form=\"own-pad\" data-forget=\"{i}\" aria-label=\"Delete saved drawing {n}\">Delete</button></span></span>"
            );
        }
        if let Some(rack) = self.doc.get_element_by_id("own-pad-marks") {
            rack.set_inner_html(&html);
        }
    }

    /// A link with its pictures put away in the browser, as the address keeps them. A picture the browser
    /// will not keep (no storage, no room, or another one under its digits) stays whole in the link.
    // shortcut: a picture worn by many units is written into every one of them here; one copy per chart if memory tells.
    fn stow(&self, link: &str) -> String {
        let store = self.win.local_storage().ok().flatten();
        symbol::stow(link, &mut |hex, picture| {
            let (Some(store), key) = (&store, format!("{PICTURES}{hex}")) else { return false };
            match store.get_item(&key) {
                Ok(Some(had)) => had == picture,
                Ok(None) => store.set_item(&key, picture).is_ok(),
                Err(_) => false,
            }
        })
    }

    /// A chart's link as the address holds it, its pictures put away, what is as the forms start left out and the
    /// rest packed, or none where the link is too long to open again.
    fn packed(&self, link: &str) -> Option<String> {
        let link = symbol::lean(&self.stow(link));
        let packed = symbol::pack(&link);
        (link.len() <= symbol::MAX_UNPACKED && packed.len() <= LONGEST).then(|| format!("#{packed}"))
    }

    /// Points a download link at a JSON file.
    fn offer(&self, id: &str, file: &JsValue, name: &str) {
        let link = self.doc.get_element_by_id(id).unwrap();
        link.set_attribute("href", &format!("data:application/json;charset=utf-8,{}", String::from(js_sys::encode_uri_component(&pretty(file))))).unwrap();
        link.set_attribute("download", &format!("{name}.json")).unwrap();
    }

    /// Points Save unit as file at the picked unit and all under it, a chart's file of its own.
    fn offer_unit(&self) {
        let (units, at) = (self.units.borrow(), self.at.get());
        let name = symbol::slug(&symbol::describe(&reader(&units[at].1, &self.settings())));
        self.offer("unit-json", &self.json(&units[at..branch(&units, at)]), &name);
    }

    /// Units as a JSON file to edit and share, the whole chart or a branch of it: its mode, its look, and
    /// the top unit or a list of them, each unit holding the units under it as its subordinates.
    fn json(&self, units: &[(usize, String)]) -> Object {
        let (ticks, tops) = (boxes(&self.form), Array::new());
        let objects: Vec<Object> = units.iter().map(|u| object(&u.1, &ticks)).collect();
        for i in 0..units.len() {
            let Some(up) = symbol::over(units, i).map(|p| &objects[p]) else {
                tops.push(&objects[i]);
                continue;
            };
            let mut under = Reflect::get(up, &UNDER.into()).unwrap();
            if under.is_undefined() {
                under = Array::new().into();
                Reflect::set(up, &UNDER.into(), &under).unwrap();
            }
            under.unchecked_ref::<Array>().push(&objects[i]);
        }
        let file = Object::new();
        Reflect::set(&file, &"mode".into(), &(if self.mode.is_empty() { "fantasy" } else { self.mode }).into()).unwrap();
        Reflect::set(&file, &"look".into(), &object(&query(&self.look), &boxes(&self.look))).unwrap();
        Reflect::set(&file, &"unit".into(), if tops.length() > 1 { &tops } else { &objects[0] }).unwrap();
        file
    }

    /// The link of a chart saved as JSON, in the mode the file names, or why the file holds no chart.
    fn link(&self, text: &str) -> Result<String, String> {
        let noun = self.noun();
        let file = parse(text, &format!("a {noun}"))?;
        let get = |key: &str| if file.is_object() { Reflect::get(&file, &key.into()).unwrap_or_default() } else { JsValue::UNDEFINED };
        let (mode, mut units) = (mode_of(&file), vec![]);
        flatten(&get("unit"), &self.form, 0, &mut units);
        if units.is_empty() {
            return Err(format!("This isn't a {noun} file. It has no \"unit\" object."));
        }
        if let Some(why) = misplaced(mode, self.tree.is_some()) {
            return Err(why.into());
        }
        if units.len() > symbol::MAX_UNITS {
            return Err(format!("This {noun} has more than {0} {1}. A {noun} can hold {0}.", symbol::MAX_UNITS, if self.tree.is_some() { "persons" } else { "units" }));
        }
        let mode = if mode.is_empty() { String::new() } else { format!("mode={mode}&") };
        // the page opens a file through its link, and the link holds no picture: they are put away first
        self.packed(&format!("{mode}{}&{}", fields(&get("look"), &self.look), symbol::to_link(&units))).ok_or_else(|| TOO_LARGE.into())
    }

    /// The address that the link of a chart opens at: the link itself or, on the Opposition tab, that of its two charts, this
    /// one in the place of the one that is asked for.
    fn opens_at(&self, link: String) -> Result<String, String> {
        let Some(mut sides) = self.sides.clone() else { return Ok(link) };
        sides[usize::from(self.asked.get() == "second")] = link[1..].into();
        Some(format!("#mode={OPPOSITION}&{}&{}", sides[0], sides[1])).filter(|url| url.len() <= LONGEST).ok_or_else(|| TOO_LARGE.into())
    }

    /// Opens a chart saved as JSON in place of this one: the page goes to the link of the chart and draws
    /// it afresh from there. A file that holds no chart is turned away.
    fn open_json(&self, text: &str) {
        let url = match self.link(text).and_then(|link| self.opens_at(link)) {
            Ok(url) => url,
            Err(why) => return self.say(&why),
        };
        if self.win.history().unwrap().push_state_with_url(&JsValue::NULL, "", Some(&url)).is_ok() {
            // a change still waiting to be written to the address would write over the chart opened
            self.win.clear_timeout_with_handle(self.timer.get());
            let _ = self.win.location().reload();
        } else {
            // Firefox takes an address of 1 MB at most
            self.say(TOO_LARGE);
        }
    }

    /// The units of a file saved as JSON, its unit first at `depth`, or why the file gives this chart none.
    /// A unit of the other mode would not draw as it was made, and is turned away.
    fn units_of(&self, file: &JsValue, depth: usize) -> Result<Vec<(usize, String)>, String> {
        let get = |key: &str| Reflect::get(file, &key.into()).unwrap_or_default();
        let mut units = vec![];
        flatten(&get("unit"), &self.form, depth, &mut units);
        if units.is_empty() {
            return Err("This isn't a unit file. It has no \"unit\" object.".into());
        }
        let mode = mode_of(file);
        if let Some(why) = misplaced(mode, self.tree.is_some()) {
            return Err(why.into());
        }
        if mode != self.mode {
            return Err(format!("These units belong to {}. Switch modes to add them.", self.elsewhere()));
        }
        Ok(units)
    }

    /// Adds a unit and all under it, last under the picked unit, and picks it to edit: each passes through
    /// the form, as a link's units do. A chart takes none of them if it cannot take them all.
    fn add(&self, new: Result<Vec<(usize, String)>, String>) {
        let room = symbol::MAX_UNITS.saturating_sub(self.units.borrow().len());
        let new = new.and_then(|new| {
            if new.len() <= room {
                return Ok(new);
            }
            let most = symbol::MAX_UNITS;
            let adds = if new.len() > most { format!("more than {most}") } else { new.len().to_string() };
            Err(format!("A chart can hold {most} units. There's room for {room} more, and this would add {adds}."))
        });
        let new = match new {
            Ok(new) => new,
            Err(why) => return self.say(&why),
        };
        let (at, more, hosts) = (self.unit(), new.len(), read(&self.units.borrow(), symbol::hosts));
        let stop = branch(&self.units.borrow(), at);
        {
            // the unit they join is collapsed no more, so that they are drawn
            let mut units = self.units.borrow_mut();
            units[at].1 = without(&units[at].1, &["collapsed"]);
            units.splice(stop..stop, new);
        }
        *self.hosts.borrow_mut() = symbol::shift(&hosts, stop..stop, more);
        self.carry();
        self.pass(stop..stop + more);
        self.draw();
        self.show(None);
        self.later();
    }

    /// Adds the unit of a file saved as JSON, and all under it, under the picked unit.
    fn graft(&self, text: &str) {
        let depth = self.units.borrow()[self.unit()].0 + 1;
        self.add(parse(text, "a unit").and_then(|file| self.units_of(&file, depth)));
    }

    /// Keeps the units of a file: one that Export library wrote, or one unit's file. What is kept
    /// already is not kept twice.
    fn take(&self, text: &str) {
        let file = match parse(text, "a unit") {
            Ok(file) => file,
            Err(why) => return self.say(&why),
        };
        let files: Array = if Array::is_array(&file) { file.unchecked_into() } else { Array::of1(&file) };
        let kept = self.kept.borrow();
        let mut have: Vec<String> = kept.iter().map(|k| pretty(&k)).collect();
        let (before, mut tree, mut other, mut over) = (kept.length(), None, 0, 0);
        for file in files.iter() {
            // asked first, as a family tree with several top persons would be passed over below
            let mode = mode_of(&file);
            if let Some(why) = misplaced(mode, false) {
                tree = Some(why.to_string());
                continue;
            }
            let unit = Reflect::get(&file, &"unit".into()).unwrap_or_default();
            let text = pretty(&file);
            // a unit nested too deeply to be written back as text could not be saved with the rest
            if text.is_empty() || !unit.is_object() || Array::is_array(&unit) || have.contains(&text) {
                continue;
            }
            // a unit of the other mode would be kept out of sight, where it could not be forgotten
            if mode != self.mode {
                other += 1;
            } else if kept.length() >= KEEPS {
                over += 1;
            } else {
                kept.push(&file);
                have.push(text);
            }
        }
        let taken = kept.length() > before;
        drop(kept);
        if taken {
            self.shelve(true);
        }
        let mut why: Vec<String> = tree.into_iter().collect();
        if other > 0 {
            why.push(format!("Some units in this file belong to {} ({other}). Switch modes to import them.", self.elsewhere()));
        }
        if over > 0 {
            why.push(format!("Some units in this file weren't added ({over}). The library is full. It holds {KEEPS} units, Fantasy and Warhammer 40,000 together."));
        }
        if !taken && why.is_empty() {
            why.push("This file has no new units for the library. A chart with several top units can't be imported. Save each one with Save unit as file, and import those files.".into());
        }
        if !why.is_empty() {
            self.say(&why.join(" "));
        }
    }

    /// What the page calls the mode of the unit charts that this one is not of.
    fn elsewhere(&self) -> &'static str {
        if self.mode == "40k" { "the fantasy mode" } else { "the Warhammer 40,000 mode" }
    }

    /// Keeps the kept units in the browser, if asked and if it will, and shows them: a tile for each of
    /// this mode's, drawn as it would be added to the chart now, and the file of them all.
    fn shelve(&self, store: bool) {
        let kept = self.kept.borrow();
        if store {
            let storage = self.win.local_storage().ok().flatten();
            match JSON::stringify(&kept).map(String::from) {
                // a browser without room for them keeps them only while the page is open, which is worth knowing
                Ok(text) if storage.is_none_or(|s| s.set_item(KEPT, &text).is_err()) => {
                    self.say("Browser storage is full or blocked. Changes to your library will be lost when this page closes. Use Export library to save it as a file.");
                }
                Ok(_) => {}
                // units that cannot be written as text leave what the browser holds as it is
                Err(_) => self.say("The library could not be saved. A unit in it is nested too deeply."),
            }
        }
        let look = self.settings();
        let mut html = String::new();
        for (i, file) in kept.iter().enumerate() {
            let get = |key: &str| Reflect::get(&file, &key.into()).unwrap_or_default();
            let unit = get("unit");
            if mode_of(&file) != self.mode || !unit.is_object() {
                continue;
            }
            let unit = fields(&unit, &self.form);
            let get = reader(&unit, &look);
            let svg = symbol::render(&get).replacen("<svg ", &format!("<svg aria-hidden=\"true\" style=\"background:{}\" ", symbol::paper(&get)), 1);
            // the card's caption is short, the buttons read out the whole description, and the pointer finds it in the title
            let (name, caption) = (symbol::esc(&symbol::describe(&get)), symbol::esc(&called(&get)));
            let _ = write!(
                html,
                "<span>{svg}<span title=\"{name}\">{caption}</span><span><button type=\"button\" data-add=\"{i}\" aria-label=\"Add {name} under the selected unit\">Add</button><button type=\"button\" data-forget=\"{i}\" aria-label=\"Delete {name} from the library\">Delete</button></span></span>"
            );
        }
        self.doc.get_element_by_id("kept-units").unwrap().set_inner_html(&html);
        self.offer("kept-json", &kept, "unit-library");
        // the kept marks are drawn in the chart's look as well
        self.rack(false);
    }

    /// The chart as one link: the look's fields and every unit's, as the address keeps it, unpacked.
    fn now(&self) -> String {
        format!("{}&{}", query(&self.look), symbol::to_link(&self.units.borrow()))
    }

    /// Notes the chart as it stands, for Undo to come back to: see `note`. Its pictures are put away in `images`, or the
    /// fifty links would each hold them all.
    fn record(&self, link: &str) {
        let mut images = self.images.borrow_mut();
        let link = symbol::stow(link, &mut |hex, picture| images.entry(hex.into()).or_insert_with(|| picture.into()) == picture);
        note(&mut self.past.borrow_mut(), &link, self.at.get());
    }

    /// Undo, or Redo: brings the chart back as it stood before its last change, or after it.
    fn walk(&self, back: bool) {
        // a change still waiting to be noted is noted first, so that it is the one taken back
        self.win.clear_timeout_with_handle(self.timer.replace(0));
        self.record(&self.now());
        let link = {
            let mut past = self.past.borrow_mut();
            let (links, at) = &mut *past;
            let to = if back { at.checked_sub(1) } else { Some(*at + 1).filter(|&to| to < links.len()) };
            to.map(|to| {
                *at = to;
                links[to].clone()
            })
        };
        // the address is written once, for the chart as it then stands
        let Some((link, at)) = link else { return self.save() };
        // as a link opens: the head is the look's fields and the first unit's
        let mut units = symbol::from_link(&symbol::unstow(&link, &|hex| self.images.borrow().get(hex).cloned()));
        // the limits on the chart's size share the look's form but belong to the screen, and stay as they are
        let limits = LIMITS.map(|id| self.doc.get_element_by_id(id).unwrap().unchecked_into::<web_sys::HtmlInputElement>());
        let values = limits.each_ref().map(|field| field.value());
        fill(&self.look, &units[0].1);
        for (field, value) in limits.iter().zip(values) {
            field.set_value(&value);
        }
        self.behead(&mut units);
        let at = at.min(units.len() - 1);
        *self.units.borrow_mut() = units;
        self.pick(at);
        self.draw();
        self.shelve(false);
        self.show(None);
        self.address(&self.now());
    }

    /// Lists the example charts of this mode at the head of the page, under their headings: each a link to its
    /// chart, which opens it as a link does, and a link that saves its file.
    fn examples(&self) {
        let (mut html, mut last) = (String::new(), "");
        for (_, heading, name, text) in presets::PRESETS.iter().filter(|p| p.0 == self.mode) {
            let Ok(link) = self.link(text) else { continue };
            if *heading != last {
                let _ = write!(html, "<h2>{}</h2>", symbol::esc(heading));
                last = heading;
            }
            let (name, file, data) = (symbol::esc(name), symbol::slug(name), String::from(js_sys::encode_uri_component(text)));
            let _ = write!(
                html,
                "<span><a href=\"{}\">{name}</a> <a href=\"data:application/json;charset=utf-8,{data}\" download=\"{file}.json\" aria-label=\"Download {name}\" title=\"Download {} file\"><svg class=\"icon\" aria-hidden=\"true\"><use href=\"#i-download\"/></svg></a></span>",
                symbol::esc(&link),
                self.noun()
            );
        }
        self.doc.get_element_by_id("examples").unwrap().insert_adjacent_html("beforeend", &html).unwrap();
    }

    /// Points the SVG link of one pair, the mark's or the chart's, at a new picture. Its PNG button
    /// paints whatever that link holds.
    fn export(&self, which: usize, svg: &str, file: &str) {
        let link = self.doc.get_element_by_id(&format!("{}svg", LINKS[which])).unwrap();
        link.set_attribute("href", &format!("data:image/svg+xml;charset=utf-8,{}", String::from(js_sys::encode_uri_component(svg)))).unwrap();
        link.set_attribute("download", &format!("{file}.svg")).unwrap();
    }

    /// Saves the picture one pair's SVG link holds as a PNG, painted only now: a large chart takes some
    /// seconds, while its button is dimmed and a second click does nothing.
    fn paint(&self, which: usize) {
        let link = |kind: &str| self.doc.get_element_by_id(&format!("{}{kind}", LINKS[which])).unwrap();
        let (svg, button) = (link("svg"), link("png"));
        let (Some(href), Some(file)) = (svg.get_attribute("href"), svg.get_attribute("download")) else { return };
        if button.get_attribute("aria-disabled").as_deref() == Some("true") {
            return;
        }
        button.set_attribute("aria-disabled", "true").unwrap();
        let (img, file) = (HtmlImageElement::new().unwrap(), format!("{}.png", file.trim_end_matches(".svg")));
        // a chart is never painted under its export size. A comparison has none to make smaller
        let least = if self.sides.is_some() { 0.0 } else { 1.0 };
        let loaded = img.clone();
        let paint = Closure::once_into_js(move || {
            let (w, h) = (f64::from(loaded.natural_width()), f64::from(loaded.natural_height()));
            png(loaded, SHARP.min((PIXELS / (w * h)).sqrt()).min(SIDE / w.max(h)).max(least), file, button);
        });
        img.set_onload(Some(paint.unchecked_ref()));
        img.set_src(&href);
    }

    /// The fragment is the save file, packed: bookmark or share the address to keep this exact chart. It
    /// is written a moment after the last change, because browsers throttle a page that rewrites its
    /// address on every step of a long drag, and that would leave a stale chart in the address bar.
    fn later(&self) {
        self.win.clear_timeout_with_handle(self.timer.get());
        self.timer.set(self.win.set_timeout_with_callback_and_timeout_and_arguments_0(self.save.as_ref().unchecked_ref(), 300).unwrap_or(0));
    }

    fn save(&self) {
        self.timer.set(0);
        // the address of the Opposition tab holds its two charts, and no chart of the form's may take their place
        if self.sides.is_some() {
            return;
        }
        // the downloads take the chart as last drawn, so a redraw still waiting comes first
        if self.waiting.get() != 0 {
            self.chart();
        }
        let link = self.now();
        self.record(&link);
        self.address(&link);
        self.able();
    }

    /// Writes the chart's link to the address bar. The address holds no picture, only its reference: the
    /// picture is kept in the browser.
    fn address(&self, link: &str) {
        let url = self.packed(link);
        if url.is_none_or(|url| self.win.history().unwrap().replace_state_with_url(&JsValue::NULL, "", Some(&url)).is_err()) {
            self.say(&format!("This {0} is too large for a link. Use Save {0} to keep it.", self.noun()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pad takes up only what it could have drawn, and gives it back letter for letter.
    #[test]
    fn pad_takes_up_its_own() {
        for d in ["", "M0,0", "M0,0 L72,48", "M4,4 L20,4 L20,40 Z M40,8 L60,8", "M0,0 L8,0 L8,8 Z M0,40 L8,48 Z"] {
            assert_eq!(drawn(d).map(|p| device(&p)).as_deref(), Some(d), "{d}");
        }
        let many = format!("M0,0{}", " L4,4".repeat(own::MAX_POINTS));
        for d in ["M1,0", "M0,0 L76,0", "M-4,0", "M+4,0", "M04,0", "M0,0  L4,4", "L4,4", "M0,0 Z Z", "M0,0 Z L4,4", "Z", "M0,0 L4,4 C8,8", "M1e999,0", "MNaN,0", "M0,0,4", "<svg>", "data:image/png;base64,AAAA", "picture:0123456789abcdef", &many] {
            assert_eq!(drawn(d), None, "{d}");
        }
        assert_eq!(drawn("M0,0 ".repeat(own::MAX_SUBPATHS + 1).trim_end()), None, "more shapes than a mark holds");
    }

    /// Undo goes back over the last fifty changes, each with the unit that was picked, and a change after an undo ends what
    /// there was to redo.
    #[test]
    fn a_change_is_noted_for_undo() {
        let mut past = (vec![], 0);
        for (link, picked) in [("a", 1), ("b", 2), ("b", 7), ("c", 3)] {
            note(&mut past, link, picked);
        }
        let entry = |link: &str, picked: usize| (link.to_string(), picked);
        assert_eq!(past, (vec![entry("a", 1), entry("b", 2), entry("c", 3)], 2), "a chart that has not changed is noted once");
        past.1 = 1;
        assert_eq!(past.0[past.1], entry("b", 2));
        note(&mut past, "d", 4);
        assert_eq!(past, (vec![entry("a", 1), entry("b", 2), entry("d", 4)], 2));
        for i in 0..60 {
            note(&mut past, &i.to_string(), i);
        }
        assert_eq!((past.0.len(), past.1, &past.0[0], &past.0[50]), (51, 50, &entry("9", 9), &entry("59", 59)));
    }

    /// The units whose attachment ended are named, three at the most.
    #[test]
    fn a_message_names_the_units_no_longer_attached() {
        let said = |n: usize, hosts: usize| parted(&["A", "B", "C", "D", "E"][..n].iter().map(|s| s.to_string()).collect::<Vec<_>>(), hosts);
        assert_eq!(said(1, 1), "A is no longer attached: the unit it was attached to was deleted.");
        assert_eq!(said(2, 1), "A and B are no longer attached: the unit they were attached to was deleted.");
        assert_eq!(said(3, 2), "A, B and C are no longer attached: the units they were attached to were deleted.");
        assert_eq!(said(5, 1), "A, B, C and 2 more are no longer attached: the unit they were attached to was deleted.");
    }

    /// A unit that is added is a copy of the selected one but for what belongs to that one alone. A new subordinate that stood
    /// for three units, as its parent unit does, would count nine times in the totals above it.
    #[test]
    fn a_new_unit_takes_over_what_it_should() {
        let unit = "name=A&folk=guard&standing=foe&count=10&fill=custom&colour=%23a9b98a&relation=embedded&attachedto=B&layout=column&stacksubs=1&collapsed=1&stack=3&override=1&image=C&imageonly=1";
        // whether an image replaces the symbol goes along: in a chart of images it is set once
        assert_eq!(fresh(unit, "add"), "name=A&folk=guard&standing=foe&count=10&fill=custom&colour=%23a9b98a&relation=&imageonly=1");
        assert_eq!(fresh(unit, "sibling"), unit.replace("&override=1&image=C", ""));
        assert_eq!(fresh(unit, "twin"), unit);
        let hero = fresh(unit, "individual");
        let has = |field: &str| hero.split('&').any(|f| f == field);
        assert!(["folk=guard", "standing=foe", "icon=hero", "relation=embedded", "labels=1", "fill=custom", "colour=%23a9b98a"].iter().all(|f| has(f)), "{hero}");
        assert!(["name=", "count=", "attachedto=", "layout=", "stacksubs=", "collapsed=", "stack=", "override=", "image="].iter().all(|f| !hero.contains(f)), "{hero}");
        assert_eq!(blank(unit), "fill=custom&colour=%23a9b98a&folk=guard&standing=foe&labels=1");
        // a field is left out by its whole name
        assert_eq!(without("name=A&stack=3&stacksubs=1&override=1", &["stack", "override"]), "name=A&stacksubs=1");
    }
}
