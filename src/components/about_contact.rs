use crate::i18n::{Copy, Lang, WHATSAPP_NUMBER};
use leptos::*;

#[component]
pub fn AboutAndContact(
    t: Signal<&'static Copy>,
    lang: ReadSignal<Lang>,
    selected_idx: ReadSignal<usize>,
    set_selected_idx: WriteSignal<usize>,
) -> impl IntoView {
    let (name, set_name) = create_signal(String::new());
    let (notes, set_notes) = create_signal(String::new());

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let copy = t.get();
        let service_label = copy
            .contact_options
            .get(selected_idx.get())
            .copied()
            .unwrap_or("Servicios Lingua Franca");

        let user_name = name.get();
        let clean_name = if user_name.trim().is_empty() {
            if lang.get() == Lang::Es {
                "un interesado"
            } else {
                "a prospective client"
            }
        } else {
            user_name.trim()
        };

        let greeting = match lang.get() {
            Lang::Es => format!(
                "¡Hola Lingua Franca! Soy {}. Me interesa: *{}*.",
                clean_name, service_label
            ),
            Lang::En => format!(
                "Hi Lingua Franca! My name is {}. I'm interested in: *{}*.",
                clean_name, service_label
            ),
        };

        let user_notes = notes.get();
        let full_msg = if user_notes.trim().is_empty() {
            greeting
        } else {
            let prefix = if lang.get() == Lang::Es {
                " Detalles: "
            } else {
                " Details: "
            };
            format!("{}{}{}", greeting, prefix, user_notes.trim())
        };

        let url = format!(
            "https://wa.me/{}?text={}",
            WHATSAPP_NUMBER,
            urlencoding::encode(&full_msg)
        );
        if let Some(win) = web_sys::window() {
            let _ = win.open_with_url_and_target(&url, "_blank");
        }
    };

    view! {
        // SOBRE NOSOTROS
        <section id="nosotros" class="py-20">
            <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="text-center mb-10">
                    <span class="inline-block px-4 py-1.5 rounded-full font-heading font-bold text-xs uppercase tracking-wider bg-[#22C55E]/15 text-[#16A34A] dark:text-[#22C55E] border border-[#22C55E]/40 mb-4">
                        {move || t.get().about_badge}
                    </span>
                    <h2 class="font-heading font-extrabold text-3xl sm:text-4xl text-slate-900 dark:text-white">
                        {move || t.get().about_title}
                    </h2>
                </div>

                <div class="space-y-5 font-body font-medium text-base sm:text-lg text-slate-600 dark:text-slate-300 leading-relaxed mb-12 text-left sm:text-center">
                    <p>{move || t.get().about_p1}</p>
                    <p>{move || t.get().about_p2}</p>
                    <p class="font-semibold text-slate-800 dark:text-slate-100">{move || t.get().about_p3}</p>
                </div>

                <div class="grid sm:grid-cols-3 gap-4 sm:gap-6">
                    {move || t.get().about_stats.iter().map(|stat| view! {
                        <div class="p-6 rounded-3xl bg-white dark:bg-[#141226] border border-slate-200 dark:border-purple-800/40 text-center shadow-sm">
                            <span class="font-heading font-extrabold text-2xl sm:text-3xl text-[#5818E8] dark:text-[#22C55E] block mb-1">
                                {stat.value}
                            </span>
                            <span class="font-body font-bold text-xs sm:text-sm text-slate-600 dark:text-slate-300">
                                {stat.label}
                            </span>
                        </div>
                    }).collect_view()}
                </div>
            </div>
        </section>

        // FORMULARIO DE CONVERSIÓN DIRECTA A WHATSAPP
        <section id="contacto" class="py-20 bg-slate-100/70 dark:bg-[#0F0D1D] border-t border-slate-200/80 dark:border-purple-900/30">
            <div class="max-w-3xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="rounded-3xl p-8 sm:p-10 bg-white dark:bg-[#141226] border-2 border-[#5818E8]/50 shadow-2xl">
                    <div class="text-center mb-8">
                        <span class="inline-block px-4 py-1.5 rounded-full font-heading font-bold text-xs uppercase tracking-wider bg-[#22C55E]/15 text-[#16A34A] dark:text-[#22C55E] mb-4">
                            {move || t.get().contact_badge}
                        </span>
                        <h2 class="font-heading font-extrabold text-2xl sm:text-3xl text-slate-900 dark:text-white mb-2">
                            {move || t.get().contact_title}
                        </h2>
                        <p class="font-body font-medium text-sm sm:text-base text-slate-600 dark:text-slate-300">
                            {move || t.get().contact_subtitle}
                        </p>
                    </div>

                    <form on:submit=on_submit class="space-y-6">
                        <div>
                            <label class="block font-heading font-bold text-xs uppercase tracking-wider text-slate-700 dark:text-slate-200 mb-3">
                                {move || t.get().contact_service_label}
                            </label>
                            <div class="grid sm:grid-cols-2 gap-2.5">
                                {move || t.get().contact_options.iter().enumerate().map(|(idx, opt)| {
                                    let is_active = move || selected_idx.get() == idx;
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| set_selected_idx.set(idx)
                                            class=move || format!(
                                                "text-left px-4 py-3 rounded-2xl border font-body font-bold text-xs sm:text-sm flex items-center justify-between transition-all {}",
                                                if is_active() {
                                                    "bg-[#5818E8] text-white border-[#5818E8] shadow-md"
                                                } else {
                                                    "bg-slate-50 dark:bg-[#0B0A14] text-slate-700 dark:text-slate-200 border-slate-200 dark:border-purple-900/50 hover:border-[#5818E8]"
                                                }
                                            )
                                        >
                                            <span>{*opt}</span>
                                            {move || is_active().then(|| view! { <span class="text-[#22C55E] ml-2">"✓"</span> })}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div class="grid sm:grid-cols-2 gap-4">
                            <div>
                                <label class="block font-heading font-bold text-xs uppercase tracking-wider text-slate-700 dark:text-slate-200 mb-2">
                                    {move || t.get().contact_name_label}
                                </label>
                                <input
                                    type="text"
                                    prop:value=name
                                    on:input=move |ev| set_name.set(event_target_value(&ev))
                                    placeholder=move || t.get().contact_name_placeholder
                                    class="w-full px-4 py-3 rounded-2xl bg-slate-50 dark:bg-[#0B0A14] border border-slate-300 dark:border-purple-900/60 font-body font-medium text-sm text-slate-900 dark:text-white focus:outline-none focus:border-[#22C55E]"
                                />
                            </div>
                            <div>
                                <label class="block font-heading font-bold text-xs uppercase tracking-wider text-slate-700 dark:text-slate-200 mb-2">
                                    {move || t.get().contact_notes_label}
                                </label>
                                <input
                                    type="text"
                                    prop:value=notes
                                    on:input=move |ev| set_notes.set(event_target_value(&ev))
                                    placeholder=move || t.get().contact_notes_placeholder
                                    class="w-full px-4 py-3 rounded-2xl bg-slate-50 dark:bg-[#0B0A14] border border-slate-300 dark:border-purple-900/60 font-body font-medium text-sm text-slate-900 dark:text-white focus:outline-none focus:border-[#22C55E]"
                                />
                            </div>
                        </div>

                        <button
                            type="submit"
                            class="w-full py-4 px-6 rounded-full font-heading font-extrabold text-sm uppercase tracking-wider bg-[#22C55E] hover:bg-[#16A34A] text-slate-950 shadow-neon-green flex items-center justify-center gap-2.5 hover:scale-[1.01] transition-all"
                        >
                            <span>{move || t.get().contact_submit}</span>
                            <span>"→"</span>
                        </button>

                        <p class="text-center font-body font-semibold text-xs text-slate-500 dark:text-slate-400">
                            {move || t.get().contact_direct_note}
                        </p>
                    </form>
                </div>
            </div>
        </section>
    }
}
