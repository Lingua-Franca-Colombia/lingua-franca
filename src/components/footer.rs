use crate::components::brand_logo::BrandLogo;
use crate::i18n::Copy;
use leptos::*;

#[component]
pub fn Footer(t: Signal<&'static Copy>) -> impl IntoView {
    let tagline = Signal::derive(move || t.get().tagline_short);

    view! {
        <footer class="bg-slate-100 dark:bg-[#08070F] border-t border-slate-200 dark:border-purple-900/40 pt-14 pb-24 lg:pb-12 relative">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="flex flex-col lg:flex-row items-center justify-between gap-8 pb-10 border-b border-slate-200 dark:border-purple-900/30">
                    <div class="text-center lg:text-left">
                        <div class="inline-flex justify-center lg:justify-start">
                            <BrandLogo size=40 tagline=tagline />
                        </div>
                        <p class="font-body font-medium text-sm text-slate-600 dark:text-slate-400 mt-3 max-w-md mx-auto lg:mx-0">
                            {move || t.get().footer_tagline}
                        </p>
                    </div>

                    <div class="flex flex-col items-center lg:items-end gap-2.5 text-center lg:text-right">
                        <span class="inline-flex items-center gap-2 px-3.5 py-1.5 rounded-full bg-[#5818E8]/15 dark:bg-[#5818E8]/30 text-[#5818E8] dark:text-[#22C55E] border border-[#5818E8]/30 font-heading font-bold text-xs">
                            <span>"🦀"</span>
                            <span>{move || t.get().wasm_badge}</span>
                        </span>
                        <p class="font-body font-semibold text-xs text-slate-500 dark:text-slate-400">
                            "WhatsApp: +57 350 427 2851 • alejandrotorres5286@gmail.com"
                        </p>
                    </div>
                </div>

                <div class="pt-8 flex flex-col sm:flex-row items-center justify-between gap-4 text-xs font-body font-semibold text-slate-500 dark:text-slate-400 text-center">
                    <p>"© 2026 Lingua Franca • " {move || t.get().footer_rights}</p>
                    <p>{move || t.get().footer_location}</p>
                </div>
            </div>

            // Burbuja flotante dirige al formulario #contacto para calificar al prospecto antes de abrir WhatsApp
            <a
                href="#contacto"
                aria-label="Ir al formulario de contacto"
                class="fixed bottom-6 right-6 z-40 w-14 h-14 rounded-full bg-[#22C55E] hover:bg-[#16A34A] text-slate-950 shadow-neon-green flex items-center justify-center font-heading font-extrabold text-xl hover:scale-110 transition-transform"
            >
                "💬"
            </a>
        </footer>
    }
}
