use crate::i18n::{Copy, ServiceCard};
use leptos::*;

#[component]
fn ServiceGrid(cards: Signal<&'static [ServiceCard]>, accent_green: bool) -> impl IntoView {
    view! {
        <div class="grid sm:grid-cols-2 lg:grid-cols-4 gap-6 mb-12">
            {move || cards.get().iter().map(|card| {
                let border_hover = if accent_green {
                    "hover:border-[#22C55E]"
                } else {
                    "hover:border-[#5818E8] dark:hover:border-[#22C55E]"
                };
                view! {
                    <article class=format!(
                        "rounded-3xl p-6 bg-white dark:bg-[#141226] border border-slate-200 dark:border-purple-800/40 {} transition-all flex flex-col justify-between shadow-sm hover:shadow-xl",
                        border_hover
                    )>
                        <div>
                            <div class="flex items-center justify-between mb-4">
                                <span class="font-heading font-bold text-[11px] px-3 py-1 rounded-full bg-slate-100 dark:bg-[#0B0A14] text-[#5818E8] dark:text-[#22C55E] border border-slate-200 dark:border-purple-900/50">
                                    {card.tag}
                                </span>
                            </div>
                            <h3 class="font-heading font-bold text-lg text-slate-900 dark:text-white mb-3 leading-snug">
                                {card.title}
                            </h3>
                            <p class="font-body font-medium text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                                {card.desc}
                            </p>
                        </div>
                    </article>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
pub fn ServicesSection(
    t: Signal<&'static Copy>,
    set_selected_service_idx: WriteSignal<usize>,
) -> impl IntoView {
    let lang_cards = Signal::derive(move || t.get().lang_cards);
    let web_cards = Signal::derive(move || t.get().web_cards);
    let log_cards = Signal::derive(move || t.get().log_cards);

    view! {
        // VERTICAL 1: IDIOMAS
        <section id="idiomas" class="py-20 bg-slate-100/70 dark:bg-[#0F0D1D] border-y border-slate-200/80 dark:border-purple-900/30">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="text-center max-w-3xl mx-auto mb-14">
                    <span class="inline-block px-4 py-1.5 rounded-full font-heading font-bold text-xs uppercase tracking-wider bg-[#5818E8]/15 dark:bg-[#5818E8]/30 text-[#5818E8] dark:text-[#22C55E] border border-[#5818E8]/30 mb-4">
                        {move || t.get().lang_badge}
                    </span>
                    <h2 class="font-heading font-extrabold text-3xl sm:text-4xl text-slate-900 dark:text-white mb-4">
                        {move || t.get().lang_title}
                    </h2>
                    <p class="font-body font-medium text-lg text-slate-600 dark:text-slate-300">
                        {move || t.get().lang_subtitle}
                    </p>
                </div>

                <ServiceGrid cards=lang_cards accent_green=false />

                <div class="text-center">
                    <a
                        href="#contacto"
                        on:click=move |_| set_selected_service_idx.set(1)
                        class="inline-flex items-center gap-2.5 px-8 py-4 rounded-full font-heading font-extrabold text-sm uppercase tracking-wide bg-[#5818E8] hover:bg-[#4912C4] text-white shadow-neon-purple hover:scale-[1.02] transition-all"
                    >
                        <span>{move || t.get().lang_cta}</span>
                        <span class="text-[#22C55E]">"↓"</span>
                    </a>
                </div>
            </div>
        </section>

        // VERTICAL 2: DESARROLLO WEB
        <section id="desarrollo-web" class="py-20">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="text-center max-w-3xl mx-auto mb-14">
                    <span class="inline-block px-4 py-1.5 rounded-full font-heading font-bold text-xs uppercase tracking-wider bg-[#22C55E]/15 text-[#16A34A] dark:text-[#22C55E] border border-[#22C55E]/40 mb-4">
                        {move || t.get().web_badge}
                    </span>
                    <h2 class="font-heading font-extrabold text-3xl sm:text-4xl text-slate-900 dark:text-white mb-4">
                        {move || t.get().web_title}
                    </h2>
                    <p class="font-body font-medium text-lg text-slate-600 dark:text-slate-300">
                        {move || t.get().web_subtitle}
                    </p>
                </div>

                <ServiceGrid cards=web_cards accent_green=true />

                <div class="text-center">
                    <a
                        href="#contacto"
                        on:click=move |_| set_selected_service_idx.set(4)
                        class="inline-flex items-center gap-2.5 px-8 py-4 rounded-full font-heading font-extrabold text-sm uppercase tracking-wide bg-[#22C55E] hover:bg-[#16A34A] text-slate-950 shadow-neon-green hover:scale-[1.02] transition-all"
                    >
                        <span>{move || t.get().web_cta}</span>
                        <span>"↓"</span>
                    </a>
                </div>
            </div>
        </section>

        // VERTICAL 3: BACK-OFFICE LOGÍSTICO (4 pilares + 2 modalidades sin botones individuales)
        <section id="logistica" class="py-20 bg-slate-100/70 dark:bg-[#0F0D1D] border-y border-slate-200/80 dark:border-purple-900/30">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="text-center max-w-3xl mx-auto mb-14">
                    <span class="inline-block px-4 py-1.5 rounded-full font-heading font-bold text-xs uppercase tracking-wider bg-[#5818E8]/15 dark:bg-[#5818E8]/30 text-[#5818E8] dark:text-[#22C55E] border border-[#5818E8]/30 mb-4">
                        {move || t.get().log_badge}
                    </span>
                    <h2 class="font-heading font-extrabold text-3xl sm:text-4xl text-slate-900 dark:text-white mb-4">
                        {move || t.get().log_title}
                    </h2>
                    <p class="font-body font-medium text-lg text-slate-600 dark:text-slate-300">
                        {move || t.get().log_subtitle}
                    </p>
                </div>

                <ServiceGrid cards=log_cards accent_green=false />

                <div class="max-w-5xl mx-auto mt-6 mb-12">
                    <h3 class="text-center font-heading font-extrabold text-xl sm:text-2xl text-slate-900 dark:text-white mb-8">
                        {move || t.get().log_tiers_title}
                    </h3>

                    <div class="grid md:grid-cols-2 gap-6 lg:gap-8">
                        {move || t.get().log_tiers.iter().enumerate().map(|(idx, tier)| {
                            let card_border = if idx == 1 {
                                "border-2 border-[#5818E8] dark:border-[#22C55E]/70"
                            } else {
                                "border border-slate-200 dark:border-purple-800/50"
                            };
                            view! {
                                <div class=format!("rounded-3xl p-7 sm:p-8 bg-white dark:bg-[#141226] {} shadow-xl flex flex-col", card_border)>
                                    <div class="flex flex-wrap items-center justify-between gap-2 mb-4">
                                        <span class="font-heading font-bold text-[11px] uppercase tracking-wider px-3 py-1 rounded-full bg-[#5818E8]/15 dark:bg-[#5818E8]/30 text-[#5818E8] dark:text-[#22C55E]">
                                            {tier.badge}
                                        </span>
                                        <span class="font-heading font-bold text-xs text-slate-500 dark:text-slate-400">
                                            {tier.horizon}
                                        </span>
                                    </div>

                                    <h4 class="font-heading font-extrabold text-xl sm:text-2xl text-slate-900 dark:text-white mb-2">
                                        {tier.title}
                                    </h4>
                                    <p class="font-body font-medium text-sm text-slate-600 dark:text-slate-300 mb-6">
                                        {tier.summary}
                                    </p>

                                    <ul class="space-y-3">
                                        {tier.deliverables.iter().map(|item| view! {
                                            <li class="flex items-start gap-2.5 font-body font-semibold text-xs sm:text-sm text-slate-700 dark:text-slate-200">
                                                <span class="text-[#22C55E] font-bold shrink-0 mt-0.5">"✓"</span>
                                                <span>{*item}</span>
                                            </li>
                                        }).collect_view()}
                                    </ul>
                                </div>
                            }
                        }).collect_view()}
                    </div>
                </div>

                // Único CTA de la vertical logística -> apunta al formulario #contacto con Back-Office preseleccionado
                <div class="text-center">
                    <a
                        href="#contacto"
                        on:click=move |_| set_selected_service_idx.set(0)
                        class="inline-flex items-center gap-2.5 px-8 py-4 rounded-full font-heading font-extrabold text-sm uppercase tracking-wide bg-[#5818E8] hover:bg-[#4912C4] text-white shadow-neon-purple hover:scale-[1.02] transition-all"
                    >
                        <span>{move || t.get().log_cta}</span>
                        <span class="text-[#22C55E]">"↓"</span>
                    </a>
                </div>
            </div>
        </section>
    }
}
