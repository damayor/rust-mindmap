//! UI strings. Texts copied from `reference/rust-mapa.html`.

use crate::model::Lang;
use crate::tabs::Tab;

pub struct Ui {
    pub title: &'static str,
    pub tab_map: &'static str,
    pub tab_glossary: &'static str,
    pub tab_syntax: &'static str,
    pub tab_bridge: &'static str,
    pub tab_quiz: &'static str,
    pub tab_route: &'static str,
    pub soon: &'static str,
    pub seen_mark: &'static str,
    pub seen_on: &'static str,
    pub seen_count: &'static str,
    pub blocks_count: &'static str,
    pub search: &'static str,
    pub category: &'static str,
    pub all: &'static str,
    pub of: &'static str,
    pub terms: &'static str,
    pub empty: &'static str,
    pub status: &'static str,
    pub st_pending: &'static str,
    pub st_prio: &'static str,
    pub st_done: &'static str,
    pub st_all: &'static str,
    pub btn_prio: &'static str,
    pub btn_prio_on: &'static str,
    pub btn_done: &'static str,
    pub btn_done_on: &'static str,
    pub t_prio: &'static str,
    pub t_prio_on: &'static str,
    pub t_done: &'static str,
    pub t_done_on: &'static str,
    pub prio: &'static str,
    pub done: &'static str,
}

const ES: Ui = Ui {
    title: "Rust: mapa mental, glosario y sintaxis",
    tab_map: "Mapa mental",
    tab_glossary: "Glosario",
    tab_syntax: "Sintaxis",
    tab_bridge: "C++ a Rust",
    tab_quiz: "Quiz",
    tab_route: "Ruta",
    soon: "Próximamente.",
    seen_mark: "Marcar como visto",
    seen_on: "Visto",
    seen_count: "vistos",
    blocks_count: "bloques vistos",
    search: "Buscar término o definición (ej: borrow, trait, Pin)",
    category: "Categoría",
    all: "Todas",
    of: "de",
    terms: "términos",
    empty: "Sin resultados.",
    status: "Estado",
    st_pending: "Pendientes",
    st_prio: "Prioritarios",
    st_done: "Archivados",
    st_all: "Todos",
    btn_prio: "Priorizar",
    btn_prio_on: "Prioritario",
    btn_done: "Ya lo sé",
    btn_done_on: "Restaurar",
    t_prio: "Marcar como prioritario",
    t_prio_on: "Quitar prioridad",
    t_done: "Ya lo conozco: archivar",
    t_done_on: "Sacar del archivo",
    prio: "prioritarios",
    done: "archivados",
};

const EN: Ui = Ui {
    title: "Rust: mind map, glossary and syntax",
    tab_map: "Mind map",
    tab_glossary: "Glossary",
    tab_syntax: "Syntax",
    tab_bridge: "C++ to Rust",
    tab_quiz: "Quiz",
    tab_route: "Roadmap",
    soon: "Coming soon.",
    seen_mark: "Mark as studied",
    seen_on: "Studied",
    seen_count: "studied",
    blocks_count: "blocks studied",
    search: "Search term or definition (e.g. borrow, trait, Pin)",
    category: "Category",
    all: "All",
    of: "of",
    terms: "terms",
    empty: "No results.",
    status: "Status",
    st_pending: "Pending",
    st_prio: "Priority",
    st_done: "Archived",
    st_all: "All",
    btn_prio: "Prioritize",
    btn_prio_on: "Priority",
    btn_done: "I know it",
    btn_done_on: "Restore",
    t_prio: "Mark as priority",
    t_prio_on: "Remove priority",
    t_done: "I already know it: archive",
    t_done_on: "Take out of the archive",
    prio: "priority",
    done: "archived",
};

impl Ui {
    /// Label for a tab. `match` must cover every variant, so adding a `Tab`
    /// without a label is a compile error (C++ `switch` only warns).
    pub fn tab(&self, tab: Tab) -> &'static str {
        match tab {
            Tab::Map => self.tab_map,
            Tab::Glossary => self.tab_glossary,
            Tab::Syntax => self.tab_syntax,
            Tab::Bridge => self.tab_bridge,
            Tab::Quiz => self.tab_quiz,
            Tab::Route => self.tab_route,
        }
    }
}

/// `&'static Ui`: a reference that lives for the whole program (the constants
/// above are baked into the binary), so it can be returned freely.
pub fn ui(lang: Lang) -> &'static Ui {
    match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
    }
}
