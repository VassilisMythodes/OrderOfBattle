//! Browser glue: builds the pickers from the tables, redraws on every change, keeps the download
//! links and the address bar in step with the form and the chart, opens a chart saved as JSON, and
//! offers the example charts of `presets`. All drawing lives in `symbol`.

mod art;
mod imperial;
mod presets;
mod symbol;
mod typefaces;

use js_sys::{Array, Object, Reflect, JSON};
use std::cell::{Cell, RefCell};
use std::fmt::Write;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, Document, Element, FormData, HtmlCanvasElement, HtmlFormElement, HtmlImageElement, UrlSearchParams, Window};

/// What the ids of the two pairs of download links start with: the mark's, then the chart's.
const LINKS: [&str; 2] = ["", "chart-"];

/// The chart's buttons, by their ids: each id is also what the button asks of `symbol::edit`.
const BUTTONS: [&str; 5] = ["add", "sibling", "cut", "left", "right"];

/// What a unit of a chart saved as JSON lists the units under it as.
const UNDER: &str = "subordinates";

/// The two limits on the chart's size on the page, Max width and Max height: each the id of its field,
/// and what the sheet's style calls it.
const LIMITS: [&str; 2] = ["wide", "tall"];

/// What the page keeps between events.
struct Page {
    win: Window,
    doc: Document,
    form: HtmlFormElement,
    /// The chart-wide choices: the mode itself and the look. The link holds them ahead of the top unit's
    /// own fields, and every unit reads them where it has no field of that name.
    look: HtmlFormElement,
    grim: bool,
    /// The chart: each unit as its depth and its fields, the fields kept as the query string the form
    /// makes of them, and every unit ahead of the units under it. A lone mark is a chart of one.
    units: RefCell<Vec<(usize, String)>>,
    /// Which unit the form is editing.
    at: Cell<usize>,
    /// The chart as last drawn, and the name to save it under: its downloads catch up with this.
    drawn: RefCell<(String, String)>,
    /// PNG export: the browser rasterises an SVG into one of these, and its load handler paints it onto
    /// a canvas. One image to each pair of links for the page's whole life, so a newer drawing always
    /// replaces an older one.
    images: [HtmlImageElement; 2],
    timer: Cell<i32>,
    save: Closure<dyn FnMut()>,
}

thread_local! {
    static PAGE: Page = Page::open();
}

fn main() {
    PAGE.with(|page| {
        // A link carries the whole chart in its fragment, the look first. Every unit of it passes through the
        // form once, the top unit last: the chart then shows each as the form reads it, and the top unit is the one to edit.
        // A fresh chart's link names its mode and nothing else, and its look keeps every default, the key's box ticked.
        let head = page.units.borrow()[0].1.clone();
        fill(&page.look, if head.split('&').all(|f| f.is_empty() || f.starts_with("mode=")) { "" } else { &head });
        // the rest of the head is the top unit's own, and nothing at all in a fresh chart's link: its form keeps its defaults
        let own = UrlSearchParams::new_with_str(&page.units.borrow()[0].1).unwrap();
        for field in query(&page.look).split('&') {
            own.delete(field.split('=').next().unwrap_or_default());
        }
        page.units.borrow_mut()[0].1 = own.to_string().into();
        let units = page.units.borrow().len();
        for i in (0..units).rev() {
            page.pick(i);
        }
        page.fit(true);
        page.draw();
        page.keep();
        page.show();
        page.examples();
    });
    on("mark", "input", |page| {
        page.units.borrow_mut()[page.at.get()].1 = query(&page.form);
        page.draw();
        page.later();
    });
    on("look", "input", |page| {
        page.draw();
        page.later();
    });
    // a limit is taken once it is whole, not at every digit of it: half a number would squeeze the chart flat
    for limit in LIMITS {
        on(limit, "change", |page| page.fit(false));
    }
    // the chart is not drawn again for this: it has not changed, and its targets keep the keyboard's place
    on("tree", "change", |page| {
        let picked: Option<usize> = page.doc.query_selector("#tree :checked").unwrap().and_then(|unit| unit.get_attribute("value")?.parse().ok());
        if let Some(i) = picked {
            page.pick(i);
            page.mark();
            page.able();
        }
    });
    for what in BUTTONS {
        on(what, "click", move |page| {
            // a dimmed button does nothing at all: the address is not so much as written again
            if page.idle(what) {
                return;
            }
            let at = symbol::edit(&mut page.units.borrow_mut(), page.at.get(), what);
            page.pick(at);
            page.draw();
            page.show();
            page.later();
        });
    }
    on("open", "click", |page| page.doc.get_element_by_id("file").unwrap().unchecked_into::<web_sys::HtmlElement>().click());
    let read = Closure::<dyn FnMut(JsValue)>::new(|text: JsValue| PAGE.with(|page| page.open_json(&text.as_string().unwrap_or_default())));
    on("file", "change", move |page| {
        let input: web_sys::HtmlInputElement = page.doc.get_element_by_id("file").unwrap().unchecked_into();
        if let Some(file) = input.files().and_then(|files| files.get(0)) {
            let _ = file.text().then(&read);
        }
        // so that the same file, once mended, can be chosen again
        input.set_value("");
    });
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

/// Lists a unit of a JSON file, and all under it, the way a chart keeps them, up to as many as a chart holds.
fn flatten(unit: &JsValue, form: &HtmlFormElement, depth: usize, units: &mut Vec<(usize, String)>) {
    if !unit.is_object() || Array::is_array(unit) || units.len() >= symbol::MAX_UNITS {
        return;
    }
    units.push((depth, fields(unit, form)));
    let under = Reflect::get(unit, &UNDER.into()).unwrap_or_default();
    if Array::is_array(&under) {
        for sub in under.unchecked_into::<Array>().iter() {
            flatten(&sub, form, depth + 1, units);
        }
    }
}

/// Offers the colours of their own that the chart's units wear in every colour well again, as the
/// swatches of `<datalist id="colours">`, each once. A browser that shows no swatches simply has none.
fn swatches(doc: &Document, units: &[symbol::Unit]) {
    let mut seen: Vec<String> = vec![];
    for colour in units.iter().flat_map(|u| symbol::worn(u.1)) {
        if !seen.contains(&colour) {
            seen.push(colour);
        }
    }
    if let Some(list) = doc.get_element_by_id("colours") {
        list.set_inner_html(&seen.iter().map(|c| format!("<option value=\"{c}\">")).collect::<String>());
    }
}

/// Runs `act` whenever `event` reaches the element with this id.
fn on(id: &str, event: &str, act: impl Fn(&Page) + 'static) {
    let heard = Closure::<dyn FnMut()>::new(move || PAGE.with(&act));
    PAGE.with(|page| page.doc.get_element_by_id(id).unwrap().add_event_listener_with_callback(event, heard.as_ref().unchecked_ref()).unwrap());
    heard.forget();
}

/// The form as a query string: the shape a unit is kept in, and linked to.
fn query(form: &HtmlFormElement) -> String {
    UrlSearchParams::new_with_str_sequence_sequence(&FormData::new_with_form(form).unwrap()).map(|q| String::from(q.to_string())).unwrap_or_default()
}

/// Sets the form to a unit's saved fields, as a fresh page opened on a link to it has them.
fn fill(form: &HtmlFormElement, fields: &str) {
    form.reset();
    let Some(saved) = Some(fields).filter(|f| !f.is_empty()).and_then(|f| UrlSearchParams::new_with_str(f).ok()) else { return };
    let controls = form.elements();
    for i in 0..controls.length() {
        let el = controls.item(i).unwrap();
        let prop = |k: &str| Reflect::get(&el, &k.into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
        let (name, kind, old) = (prop("name"), prop("type"), prop("value"));
        let named = saved.get_all(&name).includes(&old.as_str().into(), 0);
        if kind == "checkbox" {
            Reflect::set(&el, &"checked".into(), &named.into()).unwrap();
        } else if kind == "radio" {
            // only ever switched on, so a value no tile carries leaves the default standing
            if named {
                Reflect::set(&el, &"checked".into(), &true.into()).unwrap();
            }
        } else if let Some(v) = saved.get(&name) {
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

impl Page {
    fn open() -> Page {
        let win = web_sys::window().unwrap();
        let doc = win.document().unwrap();
        let form: HtmlFormElement = doc.get_element_by_id("mark").unwrap().unchecked_into();
        let look: HtmlFormElement = doc.get_element_by_id("look").unwrap().unchecked_into();
        let link = win.location().hash().unwrap_or_default();
        let link = symbol::unpack(link.get(1..).unwrap_or_default());
        let grim = UrlSearchParams::new_with_str(&link).ok().and_then(|q| q.get("mode")).as_deref() == Some("40k");
        let mode = if grim { "40k" } else { "" };
        doc.query_selector(&format!(".modes [data-mode='{mode}']")).unwrap().unwrap().set_attribute("aria-current", "page").unwrap();
        if grim {
            // the mode survives every reset of the look, and the page speaks of the Imperial Guard
            look.query_selector("[name=mode]").unwrap().unwrap().set_attribute("value", mode).unwrap();
            doc.document_element().unwrap().set_attribute("class", "grim").unwrap();
            doc.get_element_by_id("reset").unwrap().set_attribute("href", "#mode=40k").unwrap();
            doc.set_title("Order of Battle: Imperial Guard");
            let swaps = doc.query_selector_all("[data-g]").unwrap();
            for i in 0..swaps.length() {
                let el: Element = swaps.item(i).unwrap().unchecked_into();
                let text = el.get_attribute("data-g").unwrap_or_default();
                if el.has_attribute("placeholder") {
                    el.set_attribute("placeholder", &text).unwrap();
                } else {
                    el.set_text_content(Some(&text));
                }
            }
        }

        // Fill the pickers from the renderer's own tables: a <select> gets options, anything else gets picture tiles.
        for (name, items) in symbol::choices(mode) {
            let select = doc.query_selector(&format!("select[name={name}]")).unwrap();
            let host = select.clone().or_else(|| doc.get_element_by_id(name)).unwrap();
            let groups = symbol::groups(mode, name);
            let mut into = host.clone();
            for (id, label) in items {
                // a group of tiles opens under its heading, one group at a time, the first to start with
                if let Some(g) = groups.iter().position(|g| g.0 == id) {
                    let open = if g == 0 { " open" } else { "" };
                    let heading = symbol::esc(groups[g].1);
                    host.insert_adjacent_html("beforeend", &format!("<details name=\"{name}-group\"{open}><summary>{heading}</summary><div class=\"tiles\"></div></details>")).unwrap();
                    into = host.last_element_child().unwrap().last_element_child().unwrap();
                }
                let label = symbol::esc(label);
                let html = if select.is_some() {
                    format!("<option value=\"{id}\">{label}</option>")
                } else {
                    // the picture only repeats the caption under it, so screen readers are told to skip it
                    let tile = |k: &str| if k == name { id.into() } else if k == "mode" { mode.into() } else { String::new() };
                    let svg = symbol::render(&tile).replacen("<svg ", "<svg aria-hidden=\"true\" ", 1);
                    let checked = if host.child_element_count() == 0 { " checked" } else { "" };
                    format!("<label><input type=\"radio\" name=\"{name}\" value=\"{id}\"{checked}>{svg}<span>{label}</span></label>")
                };
                into.insert_adjacent_html("beforeend", &html).unwrap();
            }
        }

        let images = LINKS.map(|link| {
            let image = HtmlImageElement::new().unwrap();
            let (img, d) = (image.clone(), doc.clone());
            let paint = Closure::<dyn FnMut()>::new(move || {
                let canvas: HtmlCanvasElement = d.create_element("canvas").unwrap().unchecked_into();
                canvas.set_width(img.natural_width());
                canvas.set_height(img.natural_height());
                let Ok(Some(ctx)) = canvas.get_context("2d") else { return };
                if ctx.unchecked_into::<CanvasRenderingContext2d>().draw_image_with_html_image_element(&img, 0.0, 0.0).is_ok() {
                    // a canvas too large for the browser gives back an empty picture: better no link than that
                    if let Some(url) = canvas.to_data_url().ok().filter(|u| u.starts_with("data:image/png")) {
                        d.get_element_by_id(&format!("{link}png")).unwrap().set_attribute("href", &url).unwrap();
                    }
                }
            });
            image.set_onload(Some(paint.as_ref().unchecked_ref()));
            paint.forget();
            image
        });

        Page {
            units: RefCell::new(symbol::from_link(&link)),
            at: Cell::new(0),
            drawn: RefCell::default(),
            timer: Cell::new(0),
            save: Closure::new(|| PAGE.with(Page::save)),
            win,
            doc,
            form,
            look,
            grim,
            images,
        }
    }

    /// Puts unit `i` of the chart into the form, to be edited there.
    fn pick(&self, i: usize) {
        self.at.set(i);
        let mut units = self.units.borrow_mut();
        fill(&self.form, &units[i].1);
        // the group that holds the unit's own type opens, and the one open before closes; only the unit
        // types' groups, as anything else that folds up holds ticks and chosen options of its own
        if let Ok(Some(group)) = self.form.query_selector("#icon details:has(:checked)") {
            group.set_attribute("open", "").unwrap();
        }
        // the form does not take every field just as a link may have it, and its reading is the one that is drawn
        units[i].1 = query(&self.form);
    }

    fn draw(&self) {
        self.mark();
        self.chart();
    }

    /// Draws the mark in the form, and readies its downloads.
    fn mark(&self) {
        let (data, look) = (FormData::new_with_form(&self.form).unwrap(), FormData::new_with_form(&self.look).unwrap());
        let get = |k: &str| data.get(k).as_string().or_else(|| look.get(k).as_string()).unwrap_or_default();
        let svg = symbol::render(&get);
        let preview = self.doc.get_element_by_id("preview").unwrap();
        preview.set_inner_html(&svg);
        preview.set_attribute("style", &format!("background:{}", symbol::paper(&get))).unwrap();
        self.export(0, &symbol::dress(&svg, &get), &symbol::slug(&symbol::describe(&get)));
    }

    /// Draws the chart, with a target over each unit to pick it by. Its downloads follow a moment after
    /// the last change: a large chart is too much to paint afresh at every keystroke.
    fn chart(&self) {
        let units = self.units.borrow();
        let saved: Vec<UrlSearchParams> = units.iter().map(|u| UrlSearchParams::new_with_str(&u.1).unwrap()).collect();
        let look = UrlSearchParams::new_with_str(&query(&self.look)).unwrap();
        let look = &look;
        let gets: Vec<_> = saved.iter().map(|s| move |k: &str| s.get(k).or_else(|| look.get(k)).unwrap_or_default()).collect();
        let list: Vec<symbol::Unit> = units.iter().zip(&gets).map(|(u, get)| (u.0, get as _)).collect();
        let (svg, [w, h], boxes) = symbol::chart(&list);
        // The targets lie behind the picture, which lets a click through to them, so the one picked shows behind its mark.
        // They are read out in the chart's order, each with its level: the picture says no more, and is skipped.
        let mut html = String::new();
        for (i, b) in boxes.iter().enumerate() {
            let _ = write!(
                html,
                "<label style=\"left:{}%;top:{}%;width:{}%;height:{}%\"><input type=\"radio\" name=\"unit\" value=\"{i}\" aria-label=\"{}, level {}\"{}></label>",
                b[0] / w * 100.0,
                b[1] / h * 100.0,
                b[2] / w * 100.0,
                b[3] / h * 100.0,
                symbol::esc(&symbol::describe(list[i].1)),
                list[i].0 + 1,
                if i == self.at.get() { " checked" } else { "" }
            );
        }
        let tree = self.doc.get_element_by_id("tree").unwrap();
        tree.set_inner_html(&(html + &svg.replacen("<svg ", "<svg aria-hidden=\"true\" ", 1)));
        // the stylesheet sizes the chart on the page, from its width at half size and its shape
        tree.set_attribute("style", &format!("--half:{}px;--ratio:{};background:{}", w / 2.0, w / h, symbol::paper(list[0].1))).unwrap();
        // what does not add up is listed under the chart, and a chart that adds up lists nothing
        let problems: String = symbol::checks(&list).iter().map(|p| format!("<li>{}</li>", symbol::esc(p))).collect();
        let heading = "<p>What does not add up, as the fields state it:</p>";
        self.doc.get_element_by_id("checks").unwrap().set_inner_html(&if problems.is_empty() { String::new() } else { format!("{heading}<ul>{problems}</ul>") });
        swatches(&self.doc, &list);
        *self.drawn.borrow_mut() = (symbol::dress(&svg, list[0].1), symbol::slug(&symbol::describe_chart(&list)));
        self.able();
    }

    /// Whether one of the chart's buttons would do nothing for the picked unit: found by trying it on
    /// a copy of the chart's shape.
    fn idle(&self, what: &str) -> bool {
        let mut tried: Vec<(usize, ())> = self.units.borrow().iter().map(|u| (u.0, ())).collect();
        let units = tried.len();
        symbol::edit(&mut tried, self.at.get(), what) == self.at.get() && tried.len() == units
    }

    /// Marks each of the chart's buttons that would do nothing for the picked unit: it is dimmed, and a
    /// screen reader calls it unavailable. It still takes the keyboard, so nobody's place is lost.
    fn able(&self) {
        for what in BUTTONS {
            self.doc.get_element_by_id(what).unwrap().set_attribute("aria-disabled", if self.idle(what) { "true" } else { "false" }).unwrap();
        }
    }

    /// Brings the picked unit into sight when the chart is wider or taller than the sheet it lies on.
    /// Only the sheet is moved, never the page.
    fn show(&self) {
        let (Ok(Some(unit)), Ok(Some(sheet))) = (self.doc.query_selector("#tree :checked"), self.doc.query_selector(".sheet")) else { return };
        let (u, s) = (unit.get_bounding_client_rect(), sheet.get_bounding_client_rect());
        if u.left() < s.left() || u.right() > s.right() {
            sheet.set_scroll_left(sheet.scroll_left() + ((u.left() + u.right() - s.left() - s.right()) / 2.0) as i32);
        }
        if u.top() < s.top() || u.bottom() > s.bottom() {
            sheet.set_scroll_top(sheet.scroll_top() + ((u.top() + u.bottom() - s.top() - s.bottom()) / 2.0) as i32);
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
        self.doc.query_selector(".sheet").unwrap().unwrap().set_attribute("style", &limits).unwrap();
    }

    /// Points the chart's download links at the chart as last drawn.
    fn keep(&self) {
        let drawn = self.drawn.borrow();
        self.export(1, &drawn.0, &drawn.1);
        let link = self.doc.get_element_by_id("chart-json").unwrap();
        link.set_attribute("href", &format!("data:application/json;charset=utf-8,{}", String::from(js_sys::encode_uri_component(&self.json())))).unwrap();
        link.set_attribute("download", &format!("{}.json", drawn.1)).unwrap();
    }

    /// The chart as a JSON file to edit and share: its mode, its look, and the top unit, each unit
    /// holding the units under it as its subordinates.
    fn json(&self) -> String {
        let units = self.units.borrow();
        let ticks = boxes(&self.form);
        let objects: Vec<Object> = units.iter().map(|u| object(&u.1, &ticks)).collect();
        for i in 1..units.len() {
            let up = &objects[symbol::over(&units, i).unwrap_or(0)];
            let mut under = Reflect::get(up, &UNDER.into()).unwrap();
            if under.is_undefined() {
                under = Array::new().into();
                Reflect::set(up, &UNDER.into(), &under).unwrap();
            }
            under.unchecked_ref::<Array>().push(&objects[i]);
        }
        let file = Object::new();
        Reflect::set(&file, &"mode".into(), &(if self.grim { "40k" } else { "fantasy" }).into()).unwrap();
        Reflect::set(&file, &"look".into(), &object(&query(&self.look), &boxes(&self.look))).unwrap();
        Reflect::set(&file, &"unit".into(), &objects[0]).unwrap();
        JSON::stringify_with_replacer_and_space(&file, &JsValue::NULL, &2.into()).map(String::from).unwrap_or_default()
    }

    /// The link of a chart saved as JSON, in the mode the file names, or why the file holds no chart.
    fn link(&self, text: &str) -> Result<String, String> {
        let file = JSON::parse(text).map_err(|e| {
            let why = e.dyn_ref::<js_sys::Error>().map_or(String::new(), |e| String::from(e.message()));
            format!("This file is not a chart saved as JSON. {why}")
        })?;
        let get = |key: &str| if file.is_object() { Reflect::get(&file, &key.into()).unwrap_or_default() } else { JsValue::UNDEFINED };
        let mut units = vec![];
        flatten(&get("unit"), &self.form, 0, &mut units);
        if units.is_empty() {
            return Err("This file is not a chart saved as JSON: it has no \"unit\" object.".into());
        }
        let mode = if get("mode") == "40k" { "mode=40k&" } else { "" };
        Ok(format!("#{}", symbol::pack(&format!("{mode}{}&{}", fields(&get("look"), &self.look), symbol::to_link(&units)))))
    }

    /// Opens a chart saved as JSON in place of this one: the page goes to the link of the chart and draws
    /// it afresh from there. A file that holds no chart is turned away.
    fn open_json(&self, text: &str) {
        let url = match self.link(text) {
            Ok(url) => url,
            Err(why) => {
                let _ = self.win.alert_with_message(&why);
                return;
            }
        };
        // a change still waiting to be written to the address would write over the chart opened
        self.win.clear_timeout_with_handle(self.timer.get());
        if self.win.history().unwrap().push_state_with_url(&JsValue::NULL, "", Some(&url)).is_ok() {
            let _ = self.win.location().reload();
        }
    }

    /// Lists the example charts of this mode at the head of the page: each a link to its chart, which
    /// opens it as a link does, and a link that saves its file.
    fn examples(&self) {
        let mode = if self.grim { "40k" } else { "" };
        let mut html = String::new();
        for (_, name, text) in presets::PRESETS.iter().filter(|p| p.0 == mode) {
            let Ok(link) = self.link(text) else { continue };
            let (name, file, data) = (symbol::esc(name), symbol::slug(name), String::from(js_sys::encode_uri_component(text)));
            let _ = write!(
                html,
                "<span><a href=\"{}\">{name}</a> <a href=\"data:application/json;charset=utf-8,{data}\" download=\"{file}.json\" aria-label=\"JSON file of {name}\">JSON</a></span>",
                symbol::esc(&link)
            );
        }
        self.doc.get_element_by_id("examples").unwrap().insert_adjacent_html("beforeend", &html).unwrap();
    }

    /// Points one pair of download links, the mark's or the chart's, at a new picture.
    fn export(&self, which: usize, svg: &str, file: &str) {
        let link = |kind: &str| self.doc.get_element_by_id(&format!("{}{kind}", LINKS[which])).unwrap();
        let href = format!("data:image/svg+xml;charset=utf-8,{}", String::from(js_sys::encode_uri_component(svg)));
        let (svg_link, png_link, image) = (link("svg"), link("png"), &self.images[which]);
        svg_link.set_attribute("href", &href).unwrap();
        svg_link.set_attribute("download", &format!("{file}.svg")).unwrap();
        png_link.set_attribute("download", &format!("{file}.png")).unwrap();
        if image.src() != href {
            // no PNG link until the new picture is painted, so an old picture can never be saved under a new name
            png_link.remove_attribute("href").unwrap();
            image.set_src(&href);
        }
    }

    /// The fragment is the save file, packed: bookmark or share the address to keep this exact chart. It
    /// is written a moment after the last change, because browsers throttle a page that rewrites its
    /// address on every step of a long drag, and that would leave a stale chart in the address bar.
    fn later(&self) {
        self.win.clear_timeout_with_handle(self.timer.get());
        self.timer.set(self.win.set_timeout_with_callback_and_timeout_and_arguments_0(self.save.as_ref().unchecked_ref(), 300).unwrap_or(0));
    }

    fn save(&self) {
        let url = format!("#{}", symbol::pack(&format!("{}&{}", query(&self.look), symbol::to_link(&self.units.borrow()))));
        let _ = self.win.history().unwrap().replace_state_with_url(&JsValue::NULL, "", Some(&url));
        self.keep();
    }
}
