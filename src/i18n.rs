//! UI strings. Texts copied from `reference/rust-mapa.html`.

use crate::model::Lang;

pub struct Ui {
    pub title: &'static str,
    pub tab_glossary: &'static str,
    pub search: &'static str,
    pub category: &'static str,
    pub all: &'static str,
    pub of: &'static str,
    pub terms: &'static str,
    pub empty: &'static str,
}

const ES: Ui = Ui {
    title: "Rust: mapa mental, glosario y sintaxis",
    tab_glossary: "Glosario",
    search: "Buscar término o definición (ej: borrow, trait, Pin)",
    category: "Categoría",
    all: "Todas",
    of: "de",
    terms: "términos",
    empty: "Sin resultados.",
};

const EN: Ui = Ui {
    title: "Rust: mind map, glossary and syntax",
    tab_glossary: "Glossary",
    search: "Search term or definition (e.g. borrow, trait, Pin)",
    category: "Category",
    all: "All",
    of: "of",
    terms: "terms",
    empty: "No results.",
};

/// `&'static Ui`: a reference that lives for the whole program (the constants
/// above are baked into the binary), so it can be returned freely.
pub fn ui(lang: Lang) -> &'static Ui {
    match lang {
        Lang::Es => &ES,
        Lang::En => &EN,
    }
}
