use crate::components::{
    about_contact::AboutAndContact, footer::Footer, hero::Hero, navbar::Navbar,
    services::ServicesSection,
};
use crate::i18n::{Lang, EN_COPY, ES_COPY};
use leptos::*;

fn detect_browser_lang() -> Lang {
    let browser_lang = web_sys::window()
        .and_then(|w| w.navigator().language())
        .unwrap_or_default()
        .to_lowercase();

    if browser_lang.starts_with("en") {
        Lang::En
    } else {
        Lang::Es
    }
}

#[component]
pub fn App() -> impl IntoView {
    let (lang, set_lang) = create_signal(detect_browser_lang());
    let (dark_mode, set_dark_mode) = create_signal(true);
    // Estado compartido para preseleccionar el servicio en el formulario al pulsar cualquier CTA
    let (selected_service_idx, set_selected_service_idx) = create_signal(0usize);

    let t = Signal::derive(move || match lang.get() {
        Lang::Es => &ES_COPY,
        Lang::En => &EN_COPY,
    });

    create_effect(move |_| {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(html) = doc.document_element() {
                let class_list = html.class_list();
                if dark_mode.get() {
                    let _ = class_list.add_1("dark");
                } else {
                    let _ = class_list.remove_1("dark");
                }
            }
        }
    });

    create_effect(move |_| {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(html) = doc.document_element() {
                let lang_attr = match lang.get() {
                    Lang::Es => "es",
                    Lang::En => "en",
                };
                let _ = html.set_attribute("lang", lang_attr);
            }
        }
    });

    view! {
        <div class="min-h-screen bg-[#F8F9FA] dark:bg-[#0B0A14] text-slate-900 dark:text-slate-100 transition-colors duration-300">
            <Navbar
                lang=lang
                set_lang=set_lang
                dark_mode=dark_mode
                set_dark_mode=set_dark_mode
                t=t
            />
            <main>
                <Hero t=t />
                <ServicesSection
                    t=t
                    set_selected_service_idx=set_selected_service_idx
                />
                <AboutAndContact
                    t=t
                    lang=lang
                    selected_idx=selected_service_idx
                    set_selected_idx=set_selected_service_idx
                />
            </main>
            <Footer t=t />
        </div>
    }
}
