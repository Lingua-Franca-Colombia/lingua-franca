use leptos::*;

#[component]
pub fn BrandLogo(
    #[prop(default = 44)] size: u32,
    #[prop(default = true)] show_text: bool,
    tagline: Signal<&'static str>,
) -> impl IntoView {
    view! {
        <div class="inline-flex items-center gap-3 select-none">
            <svg
                width=size
                height=size
                viewBox="0 0 120 120"
                fill="none"
                xmlns="http://www.w3.org/2000/svg"
                class="shrink-0 drop-shadow-[0_0_12px_rgba(88,24,232,0.45)]"
                aria-hidden="true"
            >
                <circle cx="60" cy="60" r="53" class="fill-[#F8F9FA] dark:fill-[#0B0A14]" stroke="#5818E8" stroke-width="10" />
                <rect x="33" y="34" width="54" height="38" rx="4" stroke="#22C55E" stroke-width="4.5" fill="none" />
                <line x1="48" y1="79" x2="72" y2="79" stroke="#22C55E" stroke-width="4.5" stroke-linecap="round" />
                <line x1="60" y1="72" x2="60" y2="79" stroke="#22C55E" stroke-width="4.5" />
                <path d="M43 65V43L48 34L53 43V65H43Z" stroke="#22C55E" stroke-width="3.5" stroke-linejoin="round" />
                <line x1="43" y1="43" x2="53" y2="43" stroke="#22C55E" stroke-width="3.5" />
                <line x1="48" y1="43" x2="48" y2="65" stroke="#22C55E" stroke-width="3" />
                <rect x="59" y="45" width="10" height="20" rx="1.5" stroke="#22C55E" stroke-width="3.5" />
                <line x1="59" y1="51" x2="64" y2="51" stroke="#22C55E" stroke-width="3" />
                <line x1="59" y1="57" x2="64" y2="57" stroke="#22C55E" stroke-width="3" />
                <rect x="74" y="53" width="8" height="12" rx="1.5" stroke="#22C55E" stroke-width="3.5" />
                <line x1="74" y1="58" x2="82" y2="58" stroke="#22C55E" stroke-width="3" />
            </svg>

            {move || show_text.then(|| view! {
                <div class="flex flex-col leading-tight">
                    <span class="font-heading font-extrabold text-lg sm:text-xl tracking-tight text-slate-900 dark:text-white">
                        "Lingua Franca"
                    </span>
                    <span class="font-heading font-bold text-[10px] sm:text-[11px] tracking-[0.14em] uppercase text-[#5818E8] dark:text-[#22C55E]">
                        {tagline.get()}
                    </span>
                </div>
            })}
        </div>
    }
}
