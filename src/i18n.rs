#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Es,
    En,
}

impl Lang {
    pub fn toggle(self) -> Self {
        match self {
            Lang::Es => Lang::En,
            Lang::En => Lang::Es,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Es => "ES",
            Lang::En => "EN",
        }
    }
}

pub const WHATSAPP_NUMBER: &str = "573504272851";

pub struct ServiceCard {
    pub title: &'static str,
    pub desc: &'static str,
    pub tag: &'static str,
}

pub struct LogisticsTier {
    pub badge: &'static str,
    pub title: &'static str,
    pub horizon: &'static str,
    pub summary: &'static str,
    pub deliverables: &'static [&'static str],
}

pub struct StatItem {
    pub value: &'static str,
    pub label: &'static str,
}

pub struct Copy {
    pub tagline_short: &'static str,
    // Nav
    pub nav_lang: &'static str,
    pub nav_web: &'static str,
    pub nav_logistics: &'static str,
    pub nav_about: &'static str,
    pub nav_cta: &'static str,
    // Hero
    pub hero_badge: &'static str,
    pub hero_title_start: &'static str,
    pub hero_title_highlight: &'static str,
    pub hero_title_end: &'static str,
    pub hero_subtitle: &'static str,
    pub hero_cta_primary: &'static str,
    pub hero_cta_secondary: &'static str,
    // Tarjeta ecosistema Hero (sin repeticiones de años y 100% localizada)
    pub eco_header_label: &'static str,
    pub eco_pillar1_title: &'static str,
    pub eco_pillar1_sub: &'static str,
    pub eco_pillar2_title: &'static str,
    pub eco_pillar2_sub: &'static str,
    pub eco_pillar3_title: &'static str,
    pub eco_pillar3_sub: &'static str,
    // Vertical 1: Idiomas
    pub lang_badge: &'static str,
    pub lang_title: &'static str,
    pub lang_subtitle: &'static str,
    pub lang_cards: &'static [ServiceCard],
    pub lang_cta: &'static str,
    // Vertical 2: Web
    pub web_badge: &'static str,
    pub web_title: &'static str,
    pub web_subtitle: &'static str,
    pub web_cards: &'static [ServiceCard],
    pub web_cta: &'static str,
    // Vertical 3: Back-Office Logístico
    pub log_badge: &'static str,
    pub log_title: &'static str,
    pub log_subtitle: &'static str,
    pub log_cards: &'static [ServiceCard],
    pub log_tiers_title: &'static str,
    pub log_tiers: &'static [LogisticsTier],
    pub log_cta: &'static str,
    // Sobre Nosotros
    pub about_badge: &'static str,
    pub about_title: &'static str,
    pub about_p1: &'static str,
    pub about_p2: &'static str,
    pub about_p3: &'static str,
    pub about_stats: &'static [StatItem],
    // Contacto
    pub contact_badge: &'static str,
    pub contact_title: &'static str,
    pub contact_subtitle: &'static str,
    pub contact_service_label: &'static str,
    pub contact_options: &'static [&'static str],
    pub contact_name_label: &'static str,
    pub contact_name_placeholder: &'static str,
    pub contact_notes_label: &'static str,
    pub contact_notes_placeholder: &'static str,
    pub contact_submit: &'static str,
    pub contact_direct_note: &'static str,
    // Footer
    pub footer_tagline: &'static str,
    pub footer_rights: &'static str,
    pub footer_location: &'static str,
    pub wasm_badge: &'static str,
}

pub const ES_COPY: Copy = Copy {
    tagline_short: "IDIOMAS - WEB - LOGÍSTICA",
    nav_lang: "Idiomas",
    nav_web: "Web",
    nav_logistics: "Back-Office Logístico",
    nav_about: "Nosotros",
    nav_cta: "Hablemos",
    hero_badge: "100% REMOTO • COLOMBIA & USA",
    hero_title_start: "IDIOMAS,",
    hero_title_highlight: "INGENIERÍA WEB",
    hero_title_end: "Y BACK-OFFICE LOGÍSTICO.",
    hero_subtitle: "Tres pilares ejecutados con precisión: clases de idiomas en vivo, desarrollo web a medida y respaldo operativo Back-Office para brokers y empresas de transporte.",
    hero_cta_primary: "Explorar Servicios",
    hero_cta_secondary: "Hablemos de Tu Meta",
    eco_header_label: "ECOSISTEMA INTEGRAL",
    eco_pillar1_title: "Idiomas 100% Virtuales",
    eco_pillar1_sub: "Inglés • Español • Francés • Alemán (1:1 o Máx. 5)",
    eco_pillar2_title: "Desarrollo Web a Medida",
    eco_pillar2_sub: "Landing Pages • Tiendas Online • Rust / Web",
    eco_pillar3_title: "Soporte Back-Office Logístico",
    eco_pillar3_sub: "Entrada en TMS • Rastreo y Seguimiento • Gestión de Carriers",
    lang_badge: "CLASES DE IDIOMAS 100% VIRTUALES",
    lang_title: "Domina nuevos idiomas sin rodeos",
    lang_subtitle: "Metodología estructurada, comunicativa y adaptada a tus objetivos reales desde cualquier lugar.",
    lang_cards: &[
        ServiceCard {
            title: "Inglés & Español para Extranjeros",
            desc: "Nuestros programas principales. Desarrolla fluidez real, pronunciación clara y seguridad conversacional.",
            tag: "Enfoque Principal",
        },
        ServiceCard {
            title: "Francés y Alemán",
            desc: "Amplía tus horizontes académicos y profesionales con bases gramaticales sólidas y práctica constante.",
            tag: "Multilingüe",
        },
        ServiceCard {
            title: "Preparación Exámenes Internacionales",
            desc: "Entrenamiento estratégico y simulacros para certificar tu nivel (TOEFL, IELTS, Cambridge).",
            tag: "Certificaciones",
        },
        ServiceCard {
            title: "Sesiones 1:1, Grupos & Apoyo Escolar",
            desc: "Clases personalizadas o grupos de máximo 5 personas (17+). Para niños ofrecemos apoyo dedicado en tareas.",
            tag: "Máx. 5 Personas",
        },
    ],
    lang_cta: "Comenzar Mi Entrenamiento",
    web_badge: "DESARROLLO WEB & INGENIERÍA FRONTEND",
    web_title: "Presencia digital rápida, limpia y a medida",
    web_subtitle: "Desde landing pages para emprendedores hasta aplicaciones web modernas construidas con estándares de alto rendimiento.",
    web_cards: &[
        ServiceCard {
            title: "Landing Pages & Portafolios",
            desc: "Sitios rápidos, claros y optimizados para SEO que presentan tu propuesta de valor sin fricción.",
            tag: "Conversión",
        },
        ServiceCard {
            title: "Tiendas Online & Web Apps",
            desc: "Plataformas funcionales para vender productos o digitalizar procesos operativos de tu negocio.",
            tag: "A Medida",
        },
        ServiceCard {
            title: "Rendimiento Moderno (Rust / Web)",
            desc: "Arquitecturas ligeras, seguras y 100% adaptadas a dispositivos móviles desde la primera línea.",
            tag: "Alto Rendimiento",
        },
        ServiceCard {
            title: "Acompañamiento Paso a Paso",
            desc: "Comunicación transparente de principio a fin, ideal para negocios que dan su salto digital.",
            tag: "Sin Tecnicismos",
        },
    ],
    web_cta: "Cotizar Mi Proyecto Web",
    log_badge: "SOPORTE BACK-OFFICE LOGÍSTICO",
    log_title: "Respaldo operativo bilingüe para Brokers y Transportadores",
    log_subtitle: "Alivia la carga administrativa en tu TMS sin los costos fijos de contratar personal de tiempo completo.",
    log_cards: &[
        ServiceCard {
            title: "Entrada de Cargas y Limpieza TMS",
            desc: "Creación y auditoría de órdenes abiertas (remitente, destinatario, carrier, tarifas y referencias) antes de facturar.",
            tag: "Cero Errores",
        },
        ServiceCard {
            title: "Registro y Cumplimiento de Carriers",
            desc: "Recolección y archivo organizado de W-9, certificados de seguro, validación de autoridad y Rate Confirmations por carga.",
            tag: "Cumplimiento",
        },
        ServiceCard {
            title: "Rastreo y Seguimiento Bilingüe",
            desc: "Check-calls por correo, portal y WhatsApp, reportes diarios de estatus y escalación inmediata ante retrasos.",
            tag: "EN / ES Nativo",
        },
        ServiceCard {
            title: "PODs, Reclamos y Conciliación",
            desc: "Gestión de recibos (lumper, layover, detention), cruce de PODs con facturas y reporte ejecutivo de cierre.",
            tag: "Cierre Limpio",
        },
    ],
    log_tiers_title: "Modalidades de Trabajo Disponibles",
    log_tiers: &[
        LogisticsTier {
            badge: "PILOTO DE VALIDACIÓN",
            title: "Piloto Back-Office de 10 Cargas",
            horizon: "Entrega en 7 días",
            summary: "Ideal para validar nuestro flujo de trabajo directamente en tu TMS con un lote acotado de cargas reales.",
            deliverables: &[
                "Día 1: Confirmación de acceso al TMS, plantilla de reportes y reglas de escalación.",
                "Entrada y limpieza de 10 cargas abiertas (remitente, destinatario, tarifas y referencias).",
                "Registro de carriers y archivo de W-9, certificado de seguro y Rate Confirmations.",
                "Rastreo y seguimiento con hoja diaria de estatus y alerta el mismo día ante novedades.",
                "Día 7: Entrega de PODs, recibos (lumper, layover, detention) y hoja de conciliación.",
            ],
        },
        LogisticsTier {
            badge: "OPERACIÓN CONTINUA",
            title: "Bloque Operativo Mensual de 50 Cargas",
            horizon: "Cobertura de 30 días",
            summary: "Soporte mensual estructurado para mantener tu despacho al día sin contratar personal de tiempo completo.",
            deliverables: &[
                "Inicio mensual con revisión de volumen, rutas (lanes) y cadencia de reportes.",
                "Creación continua de cargas en TMS con auditoría semanal de calidad de datos.",
                "Alta continua de carriers y lista de estatus de cumplimiento siempre actualizada.",
                "Check-calls diarios, reporte de estatus y escalación inmediata de retrasos o fallas.",
                "Cierre de mes: cruce de PODs, conciliación de facturas, cartera y reporte ejecutivo.",
            ],
        },
    ],
    log_cta: "Delegar Operación Back-Office",
    about_badge: "NUESTRA HISTORIA • SIN RODEOS",
    about_title: "Predictibilidad, enfoque y trabajo directo",
    about_p1: "Mi camino en la enseñanza de idiomas comenzó en agosto de 2012, acumulando más de 14 años ayudando a estudiantes y profesionales a comunicarse con seguridad. En octubre de 2020, sin empleo en plena pandemia y con mi hijo a punto de nacer, decidí formalizar esa vocación fundando Lingua Franca. Como persona autista (Asperger), sé mejor que nadie que las ideas prosperan cuando tienen estructura, propósito y resultados tangibles.",
    about_p2: "Paralelamente, entre octubre de 2020 y noviembre de 2026 trabajé directamente en operaciones de back-office logístico para el mercado norteamericano mientras me formaba en desarrollo web, adoptando tecnologías de alto rendimiento como Rust. Hoy, como cuidador principal de mi familia, integro mis tres mayores fortalezas bajo un mismo techo: Idiomas, Desarrollo Web y Back-Office Logístico—los tres pilares que sostienen cualquier operación internacional moderna: comunicación clara, infraestructura digital sólida y ejecución operativa precisa.",
    about_p3: "Trabajar conmigo significa cero ambigüedades y total predictibilidad (what you see is what you get). Ya sea en una clase en vivo, en el desarrollo de tu página web o gestionando tus cargas en TMS y el seguimiento de tus carriers, sabes exactamente con quién hablas y qué vas a recibir desde el primer día.",
    about_stats: &[
        StatItem { value: "14+ Años", label: "Enseñando idiomas (desde 2012)" },
        StatItem { value: "6+ Años", label: "Experiencia Freight Back-Office (USA)" },
        StatItem { value: "100%", label: "Trato directo y sin intermediarios" },
    ],
    contact_badge: "EMPIEZA HOY MISMO",
    contact_title: "¿Cuál es tu próximo objetivo?",
    contact_subtitle: "Completa estos datos rápidos y te llevaremos directo a WhatsApp con el mensaje estructurado listo para enviar.",
    contact_service_label: "¿En qué te podemos ayudar?",
    contact_options: &[
        "Back-Office Logístico (Piloto 10 Cargas / Bloque 50 Cargas)",
        "Clases de Inglés o Español (1:1 / Grupo)",
        "Clases de Francés o Alemán",
        "Preparación TOEFL / IELTS / Cambridge",
        "Desarrollo Web / Landing Page / Tienda Online",
    ],
    contact_name_label: "Tu nombre o empresa",
    contact_name_placeholder: "Ej. Carlos Méndez / Apex Freight",
    contact_notes_label: "Detalles clave (opcional)",
    contact_notes_placeholder: "Ej. Busco piloto de 10 cargas / Necesito una landing page...",
    contact_submit: "Continuar a WhatsApp",
    contact_direct_note: "Atención directa sin bots • Respuesta rápida",
    footer_tagline: "Idiomas, desarrollo web y soporte back-office logístico con total predictibilidad.",
    footer_rights: "Todos los derechos reservados.",
    footer_location: "Bogotá, Colombia • Atención Remota Global",
    wasm_badge: "Interfaz compilada en Rust + WebAssembly",
};

pub const EN_COPY: Copy = Copy {
    tagline_short: "LANGUAGES - WEB - LOGISTICS",
    nav_lang: "Languages",
    nav_web: "Web Dev",
    nav_logistics: "Freight Back-Office",
    nav_about: "About",
    nav_cta: "Let's Talk",
    hero_badge: "100% REMOTE • USA & COLOMBIA",
    hero_title_start: "LANGUAGES,",
    hero_title_highlight: "WEB ENGINEERING",
    hero_title_end: "& FREIGHT BACK-OFFICE.",
    hero_subtitle: "Three disciplines executed with precision: live language coaching, custom web development, and dedicated bilingual Back-Office support for freight brokers and carriers.",
    hero_cta_primary: "Explore Services",
    hero_cta_secondary: "Let's Discuss Your Goal",
    eco_header_label: "ALL-IN-ONE ECOSYSTEM",
    eco_pillar1_title: "100% Online Language Coaching",
    eco_pillar1_sub: "English • Spanish • French • German (1:1 or Max 5)",
    eco_pillar2_title: "Custom Web Development",
    eco_pillar2_sub: "Landing Pages • Online Stores • Rust / Web",
    eco_pillar3_title: "Freight Back-Office Support",
    eco_pillar3_sub: "TMS Load Entry • Track & Trace • Carrier Onboarding",
    lang_badge: "100% ONLINE LANGUAGE COACHING",
    lang_title: "Speak new languages with clarity",
    lang_subtitle: "Structured, communicative methodology tailored to your real-world goals from anywhere.",
    lang_cards: &[
        ServiceCard {
            title: "English & Spanish for Foreigners",
            desc: "Our core programs. Build natural fluency, clear pronunciation, and speaking confidence.",
            tag: "Core Focus",
        },
        ServiceCard {
            title: "French & German",
            desc: "Expand your academic and career opportunities with solid foundations and active conversation.",
            tag: "Multilingual",
        },
        ServiceCard {
            title: "Proficiency Exam Prep",
            desc: "Strategic training and mock tests focused on certifying your level (TOEFL, IELTS, Cambridge).",
            tag: "Certifications",
        },
        ServiceCard {
            title: "1:1 Sessions, Small Groups & Tutoring",
            desc: "Private lessons or small groups (max 5 students, ages 17+). Dedicated homework support for kids.",
            tag: "Max 5 Students",
        },
    ],
    lang_cta: "Start Language Coaching",
    web_badge: "WEB DEVELOPMENT & FRONTEND ENGINEERING",
    web_title: "Fast, clean, custom-built digital presence",
    web_subtitle: "From conversion-focused landing pages to modern web apps engineered for speed and reliability.",
    web_cards: &[
        ServiceCard {
            title: "Landing Pages & Portfolios",
            desc: "Fast, SEO-ready websites crafted to present your value proposition without friction.",
            tag: "Conversion",
        },
        ServiceCard {
            title: "Online Stores & Web Apps",
            desc: "Functional solutions to sell products online or streamline your small business workflows.",
            tag: "Custom Built",
        },
        ServiceCard {
            title: "Modern Performance (Rust / Web)",
            desc: "Lightweight, secure architectures designed mobile-first from the very first line of code.",
            tag: "High Speed",
        },
        ServiceCard {
            title: "Step-by-Step Transparency",
            desc: "Clear communication from kickoff to launch, ideal for entrepreneurs taking their digital leap.",
            tag: "No Jargon",
        },
    ],
    web_cta: "Request a Web Quote",
    log_badge: "FREIGHT BACK-OFFICE & DISPATCH SUPPORT",
    log_title: "Reliable bilingual operations support for Brokers & Carriers",
    log_subtitle: "Offload repetitive TMS data entry and tracking tasks without the overhead of hiring a full-time employee.",
    log_cards: &[
        ServiceCard {
            title: "Load Entry & TMS Data Cleanup",
            desc: "Every open load built or audited in your TMS (shipper, consignee, carrier, rates, reference numbers) before invoicing.",
            tag: "Zero Fluff",
        },
        ServiceCard {
            title: "Carrier Onboarding & Compliance",
            desc: "W-9, insurance certificate, authority check, and Rate Confirmation collected and filed per load with a live status checklist.",
            tag: "Compliance",
        },
        ServiceCard {
            title: "Bilingual Track & Trace",
            desc: "Check calls by email, portal, and WhatsApp, daily status sheets, and same-day escalation on delays or missed appointments.",
            tag: "EN / ES Fluent",
        },
        ServiceCard {
            title: "PODs, Claims & Reconciliation",
            desc: "Lumper, layover, and detention receipts filed, PODs matched to loads, and clean invoice reconciliation handover.",
            tag: "Clean Closeout",
        },
    ],
    log_tiers_title: "Available Engagement Models",
    log_tiers: &[
        LogisticsTier {
            badge: "VALIDATION PILOT",
            title: "10-Load Back-Office Pilot",
            horizon: "7-day delivery",
            summary: "Designed to test my workflow directly inside your TMS on a focused batch of real shipments.",
            deliverables: &[
                "Day 1: Confirm TMS access, load list, templates, and written escalation rules.",
                "Load data entry & TMS cleanup for 10 open loads (shipper, consignee, rates, notes).",
                "Carrier onboarding with W-9, insurance certificate, and Rate Confirmation filed per load.",
                "Track & trace check calls with a daily status sheet and same-day exception alerts.",
                "Day 7: Lumper/layover/detention receipts, PODs collected, and reconciliation sheet.",
            ],
        },
        LogisticsTier {
            badge: "ONGOING OPERATIONS",
            title: "50-Load Monthly Ops Block",
            horizon: "30-day delivery",
            summary: "Structured monthly back-office coverage to keep your dispatch desk moving without full-time W-2 overhead.",
            deliverables: &[
                "Day 1 monthly kickoff confirming volume, lanes, templates, and reporting cadence.",
                "Ongoing load entry and weekly TMS data quality audits before invoicing.",
                "Continuous carrier onboarding and compliance files with an always-ready status list.",
                "Ongoing check calls, daily status reporting, and same-day delay/breakdown escalation.",
                "Month-end POD reconciliation, aging list, lumper/detention claims, and 1-page summary.",
            ],
        },
    ],
    log_cta: "Streamline Your Back-Office",
    about_badge: "OUR STORY • STRAIGHT TO THE POINT",
    about_title: "Predictability, focus, and direct execution",
    about_p1: "My journey teaching languages began in August 2012, building over 14 years of experience helping students and professionals communicate with confidence. In October 2020, unemployed during the pandemic with my son about to be born, I formalized that calling by founding Lingua Franca. Being on the autism spectrum (Asperger's), I thrive on clear structure, deep focus, and tangible results.",
    about_p2: "Alongside teaching, from October 2020 through November 2026 I worked hands-on in freight back-office operations for the US logistics market while training in web development—eventually adopting Rust for high-performance engineering. Today, as my family's primary caregiver, I bring my three core strengths together under one roof: Languages, Web Development, and Freight Back-Office Support—the exact pillars of modern cross-border business.",
    about_p3: "Working with me means zero ambiguity and complete predictability (what you see is what you get). Whether in a live language session, building your business website, or managing TMS load entry and carrier tracking, you know exactly who you're dealing with and what will be delivered from day one.",
    about_stats: &[
        StatItem { value: "14+ Yrs", label: "Language Teaching (Since 2012)" },
        StatItem { value: "6+ Yrs", label: "US Freight Back-Office Experience" },
        StatItem { value: "100%", label: "Direct, No-Fluff Communication" },
    ],
    contact_badge: "START TODAY",
    contact_title: "What is your next goal?",
    contact_subtitle: "Fill in these quick details and we will open WhatsApp with your structured inquiry ready to send.",
    contact_service_label: "How can we help you?",
    contact_options: &[
        "Freight Back-Office (10-Load Pilot / 50-Load Monthly Block)",
        "English or Spanish Classes (1:1 / Group)",
        "French or German Classes",
        "TOEFL / IELTS / Cambridge Prep",
        "Web Development / Landing Page / Store",
    ],
    contact_name_label: "Your name or company",
    contact_name_placeholder: "e.g. Alex Johnson / Apex Logistics",
    contact_notes_label: "Key details (optional)",
    contact_notes_placeholder: "e.g. Interested in the 10-load pilot / Need a landing page...",
    contact_submit: "Continue to WhatsApp",
    contact_direct_note: "Direct human attention • Fast response",
    footer_tagline: "Languages, web engineering, and freight back-office support with full predictability.",
    footer_rights: "All rights reserved.",
    footer_location: "Bogotá, Colombia • Remote Worldwide",
    wasm_badge: "UI compiled in Rust + WebAssembly",
};
