use crate::i18n::Copy;
use leptos::*;

#[component]
pub fn Hero(t: Signal<&'static Copy>) -> impl IntoView {
    view! {
        <section class="relative overflow-hidden pt-12 pb-20 lg:pt-20 lg:pb-28">
            <div aria-hidden="true" class="pointer-events-none absolute -top-24 -left-24 w-96 h-96 rounded-full bg-[#5818E8]/25 blur-3xl"></div>
            <div aria-hidden="true" class="pointer-events-none absolute top-32 -right-24 w-96 h-96 rounded-full bg-[#22C55E]/15 blur-3xl"></div>

            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 relative z-10">
                <div class="grid lg:grid-cols-12 gap-10 lg:gap-12 items-center">
                    <div class="lg:col-span-7 text-center lg:text-left">
                        <div class="inline-flex items-center gap-2 px-4 py-1.5 rounded-full bg-[#5818E8]/15 dark:bg-[#5818E8]/25 border border-[#5818E8]/40 text-[#5818E8] dark:text-[#22C55E] font-heading font-bold text-xs tracking-wider uppercase mb-6">
                            <span>"⚡"</span>
                            <span>{move || t.get().hero_badge}</span>
                        </div>

                        <h1 class="font-heading font-extrabold text-3xl sm:text-5xl lg:text-[50px] leading-[1.12] tracking-tight text-slate-900 dark:text-white mb-6">
                            {move || t.get().hero_title_start} " "
                            <span class="text-transparent bg-clip-text bg-gradient-to-r from-[#5818E8] via-[#7C3AED] to-[#22C55E]">
                                {move || t.get().hero_title_highlight}
                            </span> " "
                            {move || t.get().hero_title_end}
                        </h1>

                        <p class="font-body font-medium text-lg sm:text-xl text-slate-600 dark:text-slate-300 max-w-2xl mx-auto lg:mx-0 leading-relaxed mb-9">
                            {move || t.get().hero_subtitle}
                        </p>

                        <div class="flex flex-col sm:flex-row items-center justify-center lg:justify-start gap-4">
                            <a
                                href="#idiomas"
                                class="w-full sm:w-auto inline-flex items-center justify-center gap-2.5 px-7 py-4 rounded-full font-heading font-extrabold text-sm uppercase tracking-wide bg-[#5818E8] hover:bg-[#4912C4] text-white shadow-neon-purple hover:scale-[1.02] transition-all"
                            >
                                <span>{move || t.get().hero_cta_primary}</span>
                                <span class="text-[#22C55E]">"↓"</span>
                            </a>

                            <a
                                href="#contacto"
                                class="w-full sm:w-auto inline-flex items-center justify-center gap-2.5 px-7 py-4 rounded-full font-heading font-extrabold text-sm uppercase tracking-wide bg-[#22C55E] hover:bg-[#16A34A] text-slate-950 shadow-neon-green hover:scale-[1.02] transition-all"
                            >
                                <span>{move || t.get().hero_cta_secondary}</span>
                            </a>
                        </div>
                    </div>

                    // Tarjeta limpia del ecosistema (sin "lingua-franca.app" ni cifras repetidas de años)
                    <div class="lg:col-span-5">
                        <div class="mx-auto max-w-md rounded-3xl p-6 sm:p-8 bg-white dark:bg-[#141226] border-2 border-[#5818E8]/40 dark:border-[#5818E8]/60 shadow-2xl">
                            <div class="flex items-center justify-between pb-4 mb-6 border-b border-slate-200 dark:border-purple-900/50">
                                <div class="flex items-center gap-2">
                                    <span class="w-3 h-3 rounded-full bg-rose-500"></span>
                                    <span class="w-3 h-3 rounded-full bg-amber-400"></span>
                                    <span class="w-3 h-3 rounded-full bg-[#22C55E]"></span>
                                </div>
                                <span class="font-heading font-bold text-[11px] uppercase tracking-wider text-slate-400">
                                    {move || t.get().eco_header_label}
                                </span>
                            </div>

                            <div class="space-y-4">
                                <a href="#idiomas" class="block p-4 rounded-2xl bg-slate-100 dark:bg-[#0B0A14] border border-purple-500/30 hover:border-[#5818E8] transition-colors">
                                    <p class="font-heading font-bold text-sm text-slate-900 dark:text-white">
                                        {move || t.get().eco_pillar1_title}
                                    </p>
                                    <p class="font-body font-semibold text-xs text-[#5818E8] dark:text-[#22C55E] mt-1">
                                        {move || t.get().eco_pillar1_sub}
                                    </p>
                                </a>

                                <a href="#desarrollo-web" class="block p-4 rounded-2xl bg-slate-100 dark:bg-[#0B0A14] border border-emerald-500/30 hover:border-[#22C55E] transition-colors">
                                    <p class="font-heading font-bold text-sm text-slate-900 dark:text-white">
                                        {move || t.get().eco_pillar2_title}
                                    </p>
                                    <p class="font-body font-semibold text-xs text-slate-500 dark:text-slate-400 mt-1">
                                        {move || t.get().eco_pillar2_sub}
                                    </p>
                                </a>

                                <a href="#logistica" class="block p-4 rounded-2xl bg-slate-100 dark:bg-[#0B0A14] border border-purple-500/30 hover:border-[#5818E8] transition-colors">
                                    <p class="font-heading font-bold text-sm text-slate-900 dark:text-white">
                                        {move || t.get().eco_pillar3_title}
                                    </p>
                                    <p class="font-body font-semibold text-xs text-[#5818E8] dark:text-[#22C55E] mt-1">
                                        {move || t.get().eco_pillar3_sub}
                                    </p>
                                </a>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
