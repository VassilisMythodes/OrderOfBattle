//! Browser glue: builds the pickers from the tables, redraws on every change, keeps the download
//! links and the address bar in step with the form. All drawing lives in `symbol`.

mod art;
mod symbol;

use js_sys::Reflect;
use std::cell::Cell;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, Document, FormData, HtmlCanvasElement, HtmlFormElement, HtmlImageElement, UrlSearchParams};

fn main() {
    let win = web_sys::window().unwrap();
    let doc = win.document().unwrap();
    let form: HtmlFormElement = doc.get_element_by_id("mark").unwrap().unchecked_into();

    // Fill the pickers from the renderer's own tables: a <select> gets options, anything else gets picture tiles.
    for (name, items) in symbol::choices() {
        let select = doc.query_selector(&format!("select[name={name}]")).unwrap();
        let host = select.clone().or_else(|| doc.get_element_by_id(name)).unwrap();
        for (id, label) in items {
            let label = symbol::esc(label);
            let html = if select.is_some() {
                format!("<option value=\"{id}\">{label}</option>")
            } else {
                // the picture only repeats the caption under it, so screen readers are told to skip it
                let svg = symbol::render(&|k| if k == name { id.into() } else { String::new() }).replacen("<svg ", "<svg aria-hidden=\"true\" ", 1);
                let checked = if host.child_element_count() == 0 { " checked" } else { "" };
                format!("<label><input type=\"radio\" name=\"{name}\" value=\"{id}\"{checked}>{svg}<span>{label}</span></label>")
            };
            host.insert_adjacent_html("beforeend", &html).unwrap();
        }
    }

    // A link carries the whole form in its fragment: put it back before the first draw.
    let hash = win.location().hash().unwrap_or_default();
    if let Some(saved) = hash.get(1..).filter(|h| !h.is_empty()).and_then(|h| UrlSearchParams::new_with_str(h).ok()) {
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
                // a control that would not take the value (no such option, not a colour, not a number) keeps its own
                if !prop("value").eq_ignore_ascii_case(&v) {
                    Reflect::set(&el, &"value".into(), &old.into()).unwrap();
                }
            }
        }
    }

    // PNG export: the browser rasterises the SVG into this image, and its load handler paints it
    // onto a canvas. One image for the page's whole life, so a newer drawing always replaces an older one.
    let image = HtmlImageElement::new().unwrap();
    let (img, d) = (image.clone(), doc.clone());
    let paint = Closure::<dyn FnMut()>::new(move || {
        let canvas: HtmlCanvasElement = d.create_element("canvas").unwrap().unchecked_into();
        canvas.set_width(img.natural_width());
        canvas.set_height(img.natural_height());
        let ctx: CanvasRenderingContext2d = canvas.get_context("2d").unwrap().unwrap().unchecked_into();
        if ctx.draw_image_with_html_image_element(&img, 0.0, 0.0).is_ok() {
            // a canvas too large for the browser gives back an empty picture: better no link than that
            if let Some(url) = canvas.to_data_url().ok().filter(|u| u.starts_with("data:image/png")) {
                d.get_element_by_id("png").unwrap().set_attribute("href", &url).unwrap();
            }
        }
    });
    image.set_onload(Some(paint.as_ref().unchecked_ref()));
    paint.forget();

    // The fragment is the save file: bookmark or share the address to keep this exact mark. It is
    // written a moment after the last change, because browsers throttle a page that rewrites its
    // address on every step of a long drag, and that would leave a stale mark in the address bar.
    let save = Closure::<dyn FnMut()>::new({
        let (win, form) = (win.clone(), form.clone());
        move || {
            if let Ok(query) = UrlSearchParams::new_with_str_sequence_sequence(&FormData::new_with_form(&form).unwrap()) {
                let url = format!("#{}", String::from(query.to_string()));
                let _ = win.history().unwrap().replace_state_with_url(&JsValue::NULL, "", Some(&url));
            }
        }
    });
    let timer = Cell::new(0);
    let redraw = Closure::<dyn FnMut()>::new({
        let (doc, form, image) = (doc.clone(), form.clone(), image.clone());
        move || {
            draw(&doc, &form, &image);
            win.clear_timeout_with_handle(timer.get());
            timer.set(win.set_timeout_with_callback_and_timeout_and_arguments_0(save.as_ref().unchecked_ref(), 300).unwrap_or(0));
        }
    });
    form.add_event_listener_with_callback("input", redraw.as_ref().unchecked_ref()).unwrap();
    redraw.forget();
    draw(&doc, &form, &image);
}

fn draw(doc: &Document, form: &HtmlFormElement, image: &HtmlImageElement) {
    let data = FormData::new_with_form(form).unwrap();
    let get = |k: &str| data.get(k).as_string().unwrap_or_default();
    let svg = symbol::render(&get);
    doc.get_element_by_id("preview").unwrap().set_inner_html(&svg);

    let file = symbol::slug(&symbol::describe(&get));
    let href = format!("data:image/svg+xml;charset=utf-8,{}", String::from(js_sys::encode_uri_component(&svg)));
    let (svg_link, png_link) = (doc.get_element_by_id("svg").unwrap(), doc.get_element_by_id("png").unwrap());
    svg_link.set_attribute("href", &href).unwrap();
    svg_link.set_attribute("download", &format!("{file}.svg")).unwrap();
    png_link.set_attribute("download", &format!("{file}.png")).unwrap();
    if image.src() != href {
        // no PNG link until the new picture is painted, so an old picture can never be saved under a new name
        png_link.remove_attribute("href").unwrap();
        image.set_src(&href);
    }
}
