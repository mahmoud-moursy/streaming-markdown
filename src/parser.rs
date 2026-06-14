pub struct Parser<T: Iterator<Item = char>> {
    stream: T,
    current_token: Element,
}

pub enum Element {
    Heading {
        content: Box<Element>,
        level: HeaderLevel,
        id: Option<String>,
    },
    Link {
        content: Box<Element>,
        url: String,
        link_type: LinkType,
    },
    List {
        content: Vec<Element>,
        list_type: ListType,
    },
    HorizontalRule,
    Code {
        content: String,
        language: Option<String>,
        block: bool,
    },
    Table {
        headings: Vec<Element>,
        rows: Vec<Vec<Element>>,
    },
    Chain(Vec<Element>),
}

pub enum HeaderLevel {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
}

pub enum LinkType {
    Url,
    Footnote,
}

pub enum ListType {
    Unordered,
    Ordered,
    TaskList(Vec<bool>),
}

pub enum Style {
    Bold,
    Italic,
    Strikethrough,
    Highlight,
    Subscript,
    Superscript,
    Link {
        link_type: LinkType,
        resource: String,
    },
}
