use crate::components::brand_logo::BrandLogo;
use crate::i18n::{Copy, Lang};
use leptos::*;

#[component]
pub fn Navbar(
    lang: ReadSignal<Lang>,
    set_lang: WriteSignal<Lang>,
    dark_mode: ReadSignal<bool>,
    set_dark_mode: WriteSignal<bool>,
    t: Signal<&'static Copy>,
) -> impl IntoView {
    let (menu_open, set_menu_open) = create_signal(false);

    let tagline = Signal::derive(move || t.get().tagline_short);

    view! {
        <header class="sticky top-0 z-50 backdrop-blur-md bg-white/85 dark:bg-[#0B0A14]/85 border-b border-slate-200/80 dark:border-purple-900/40 transition-colors">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-20 flex items-center justify-between gap-4">
                <a href="#" aria-label="Lingua Franca Home" class="shrink-0">
                    <BrandLogo size=40 tagline=tagline />
                </a>

                <nav class="hidden lg:flex items-center gap-7 font-body font-bold text-sm text-slate-700 dark:text-slate-200">
                    <a href="#idiomas" class="hover:text-[#5818E8] dark:hover:text-[#22C55E] transition-colors">
                        {move || t.get().nav_lang}
                    </a>
                    <a href="#desarrollo-web" class="hover:text-[#5818E8] dark:hover:text-[#22C55E] transition-colors">
                        {move || t.get().nav_web}
                    </a>
                    <a href="#logistica" class="hover:text-[#5818E8] dark:hover:text-[#22C55E] transition-colors">
                        {move || t.get().nav_logistics}
                    </a>
                    <a href="#nosotros" class="hover:text-[#5818E8] dark:hover:text-[#22C55E] transition-colors">
                        {move || t.get().nav_about}
                    </a>
                </nav>

                <div class="flex items-center gap-2 sm:gap-3 shrink-0">
                    <button
                        type="button"
                        on:click=move |_| set_lang.update(|l| *l = l.toggle())
                        aria-label="Switch language"
                        class="inline-flex items-center gap-1.5 px-3 py-2 rounded-full text-xs font-heading font-bold border border-slate-300 dark:border-purple-700/60 bg-slate-100/80 dark:bg-[#141226] text-slate-800 dark:text-slate-100 hover:border-[#5818E8] dark:hover:border-[#22C55E] transition-all"
                    >
                        <span class="text-[#5818E8] dark:text-[#22C55E]">"🌐"</span>
                        <span>{move || lang.get().code()}</span>
                    </button>

                    <button
                        type="button"
                        on:click=move |_| set_dark_mode.update(|d| *d = !*d)
                        aria-label="Toggle theme"
                        class="p-2.5 rounded-full border border-slate-300 dark:border-purple-700/60 bg-slate-100/80 dark:bg-[#141226] text-slate-800 dark:text-[#22C55E] hover:border-[#5818E8] dark:hover:border-[#22C55E] transition-all"
                    >
                        {move || if dark_mode.get() { "☀️" } else { "🌙" }}
                    </button>

                    // Redirige directamente al formulario #contacto
                    <a
                        href="#contacto"
                        class="hidden sm:inline-flex items-center gap-2 px-5 py-2.5 rounded-full font-heading font-bold text-xs uppercase tracking-wider bg-[#5818E8] hover:bg-[#4912C4] text-white shadow-neon-purple transition-all"
                    >
                        <span>{move || t.get().nav_cta}</span>
                    </a>

                    <button
                        type="button"
                        on:click=move |_| set_menu_open.update(|o| *o = !*o)
                        aria-label="Menu"
                        class="lg:hidden p-2 rounded-lg text-slate-700 dark:text-slate-200 hover:bg-slate-200/50 dark:hover:bg-purple-900/30"
                    >
                        {move || if menu_open.get() { "✕" } else { "☰" }}
                    </button>
                </div>
            </div>

            {move || menu_open.get().then(|| view! {
                <div class="lg:hidden px-6 pt-3 pb-6 space-y-3 bg-white dark:bg-[#0B0A14] border-b border-slate-200 dark:border-purple-900/40">
                    <a href="#idiomas" on:click=move |_| set_menu_open.set(false) class="block py-2 font-heading font-bold text-sm">
                        {t.get().nav_lang}
                    </a>
                    <a href="#desarrollo-web" on:click=move |_| set_menu_open.set(false) class="block py-2 font-heading font-bold text-sm">
                        {t.get().nav_web}
                    </a>
                    <a href="#logistica" on:click=move |_| set_menu_open.set(false) class="block py-2 font-heading font-bold text-sm">
                        {t.get().nav_logistics}
                    </a>
                    <a href="#nosotros" on:click=move |_| set_menu_open.set(false) class="block py-2 font-heading font-bold text-sm">
                        {t.get().nav_about}
                    </a>
                    <a
                        href="#contacto"
                        on:click=move |_| set_menu_open.set(false)
                        class="sm:hidden w-full inline-flex items-center justify-center gap-2 px-5 py-3 rounded-full font-heading font-bold text-xs uppercase tracking-wider bg-[#5818E8] text-white mt-2"
                    >
                        <span>{t.get().nav_cta}</span>
                    </a>
                </div>
            })}
        </header>
    }
}
