#[derive(Debug)]
pub struct Packet {
    type_: String,
    contents: Vec<PacketContent>,
    doc: Option<String>,
    class_name: String,
    filename: String
}

/// Types and constants generated on their own, not as part of a packet
/// (`<definitions>`).
#[derive(Debug)]
pub struct Definitions {
    name: String,
    doc: Option<String>,
    contents: Vec<DefinitionsContent>
}

#[derive(Debug)]
pub enum DefinitionsContent {
    Simple(SimpleType),
    Constant(Constant)
}

pub use ::schema::ast::Constant;

impl Definitions {
    pub fn new(name: String, doc: Option<String>) -> Self {
        Definitions { name, doc, contents: Vec::new() }
    }

    /// The name of the generated files, as the XML gives it.
    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }

    pub fn contents(&self) -> &[DefinitionsContent] {
        &self.contents
    }

    pub fn add_content(&mut self, content: DefinitionsContent) {
        self.contents.push(content);
    }
}

#[derive(Debug)]
pub enum PacketContent {
    Include(String, bool),
    Element(Element),
    Simple(SimpleType),
    Complex(ComplexType)
}

#[derive(Debug, Clone)]
pub struct ComplexType {
    name: String,
    content: ComplexTypeContent,
    doc: Option<String>,
    anonymous: bool,
    inline: bool
}

#[derive(Debug, Clone)]
pub enum ComplexTypeContent {
    Seq(Sequence),
    Choice(Choice),
    /// A `<choice selector="...">`: exactly one of its branches is there,
    /// the one the selector's value picks.
    Selected(Selected),
    Empty
}

/// A choice whose branch is picked by the value of an earlier element of the
/// same packet or sequence, the selector. The element standing for the
/// choice has this as its type.
#[derive(Debug, Clone)]
pub struct Selected {
    selector: String,
    selector_type: String,
    cases: Vec<Case>,
    doc: Option<String>
}

/// One branch of a [`Selected`].
#[derive(Debug, Clone)]
pub struct Case {
    value: Option<String>,
    elements: Vec<Element>,
    doc: Option<String>
}

impl Selected {
    pub fn new(selector: String, doc: Option<String>) -> Self {
        Selected { selector, selector_type: String::new(), cases: Vec::new(), doc }
    }

    /// The name of the selector element.
    pub fn selector(&self) -> &String {
        &self.selector
    }

    /// The resolved type of the selector element. Known once
    /// the graph passes have checked the choice.
    pub fn selector_type(&self) -> &String {
        &self.selector_type
    }

    pub fn set_selector_type(&mut self, type_: String) {
        self.selector_type = type_;
    }

    pub fn cases(&self) -> &[Case] {
        &self.cases
    }

    pub fn cases_mut(&mut self) -> &mut [Case] {
        &mut self.cases
    }

    pub fn add_case(&mut self, case: Case) {
        self.cases.push(case);
    }

    #[allow(dead_code)]
    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }

    /// The elements of all branches, each name once (a name means the same
    /// element in every branch that has it), in the order they first come.
    pub fn members(&self) -> Vec<&Element> {
        let mut out: Vec<&Element> = Vec::new();
        for case in &self.cases {
            for elem in case.elements() {
                if !out.iter().any(|e| e.name() == elem.name()) {
                    out.push(elem);
                }
            }
        }
        out
    }
}

impl Case {
    pub fn new(value: Option<String>, doc: Option<String>) -> Self {
        Case { value, elements: Vec::new(), doc }
    }

    /// The selector's value this branch is for, as the XML writes it (an
    /// enumerator or an integer); `None` for the default branch.
    pub fn value(&self) -> &Option<String> {
        &self.value
    }

    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    pub fn elements_mut(&mut self) -> &mut Vec<Element> {
        &mut self.elements
    }

    pub fn add_element(&mut self, element: Element) {
        self.elements.push(element);
    }

    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }
}

use heck::ToUpperCamelCase;
pub use ::schema::ast::Occurs;

#[derive(Debug, Clone)]
pub struct Sequence {
    elements: Vec<Element>,
    doc: Option<String>,
    occurs: Option<Occurs>,
    size_occurs: Option<String>,
    inline: bool
}

#[derive(Debug, Clone)]
pub struct Choice {
    elements: Vec<Element>,
    doc: Option<String>,
    occurs: Option<Occurs>,
    size_occurs: Option<String>,
    inline_seqs: ::std::collections::HashMap<String, Sequence>
}

#[derive(Debug, Clone)]
pub struct Element {
    name: String,
    type_: String,
    id: u32,
    doc: Option<String>,
    occurs: Option<Occurs>,
    size_occurs: Option<String>,
    init: ElementInitValue,
    anonymous: bool,
    reference: bool,
    enum_type: Option<String>,
    is_defined: bool,
    special_read_write: Option<String>,
    bits: Option<u32>,
    occur_is_defined: bool,
    bitset: Option<Bitset>,
    occurs_ref: Option<String>,
    occurs_bits: Option<(String, Option<String>)>
}

#[derive(Debug, Clone)]
pub struct Bitset {
    pub size: u32,
    pub start: u32,
    pub name: String
}

#[derive(Debug, Clone)]
pub struct SimpleType {
    name: String,
    /// The name as the XML has it (`name` is in upper camel case).
    xml_name: String,
    contents: Vec<SimpleTypeContent>,
    doc: Option<String>,
    scoped: bool
}

#[derive(Debug, Clone)]
pub enum SimpleTypeContent {
    Restriction(Restriction)
}

#[derive(Debug, Clone)]
pub struct Restriction {
    base: String,
    doc: Option<String>,
    contents: Vec<RestrictionContent>
}

#[derive(Debug, Clone)]
pub enum RestrictionContent {
    Enumeration(Enumeration),
    Length(u32),
    MinValue(String),
    MaxValue(String)
}

#[derive(Debug, Clone)]
pub struct Enumeration {
    value: String,
    id: i64,
    doc: Option<String>
}

pub use ::schema::ast::ElementInitValue;

impl PacketContent {
    #[inline]
    pub fn type_from_name(content: &PacketContent) -> Option<String> {
        match content {
            PacketContent::Simple(s) => Some(s.name().to_owned()),
            PacketContent::Complex(c) => Some(c.name().to_owned()),
            _ => None
        }
    }

    #[inline]
    #[allow(dead_code)]
    pub fn enum_type(content: &PacketContent) -> Option<String> {
        match content {
            PacketContent::Element(elem) => elem.enum_type().to_owned(),
            _ => None
        }
    }

    #[inline]
    pub fn is_type(content: &PacketContent) -> bool {
        match content {
            PacketContent::Simple(_) | PacketContent::Complex(_) => true,
            _ => false
        }
    }
}

impl Packet {
    pub fn new(type_: String
               , doc: Option<String>) -> Self {
        use ::heck::*;
        let name = type_.clone().to_upper_camel_case();
        let (class_name, filename) = if name.starts_with("Isc") {
            (name.clone(),
             name.clone().to_snake_case())
        } else {
            if name.starts_with("Pakcs") {
                let name = "Cli".to_string() + &name[5..];
                (name.clone(),
                 name.clone().to_snake_case())
            } else {
                let name = "Srv".to_string() + &name[5..];
                (name.clone(),
                 name.clone().to_snake_case())
            }
        };

        Packet{
            type_,
            contents: Vec::new(),
            doc: doc,
            class_name: class_name,
            filename: filename
        }
    }

    pub fn add_content(&mut self, content: PacketContent) {
        self.contents.push(content);
    }

    /// Resolve packet-local simple types only after all includes and forward
    /// declarations are available. Graph edges and both backends then see the
    /// same spelling as the declaration, without changing external types.
    pub fn resolve_simple_type_names(&mut self) {
        use std::collections::HashMap;

        let names: HashMap<_, _> = self.contents.iter().filter_map(|content| match content {
            PacketContent::Simple(s) if s.xml_name != s.name => {
                Some((s.xml_name.clone(), s.name.clone()))
            },
            _ => None,
        }).collect();
        if names.is_empty() {
            return;
        }

        let resolve = |e: &mut Element| {
            if let Some(name) = names.get(&e.type_) {
                if let ElementInitValue::Default(value) = &mut e.init {
                    if let Some((ty, member)) = value.split_once("::") {
                        if ty == e.type_ {
                            *value = format!("{}::{}", name, member);
                        }
                    }
                }
                e.type_.clone_from(name);
            }
        };
        for content in &mut self.contents {
            match content {
                PacketContent::Element(e) => resolve(e),
                PacketContent::Complex(c) => match &mut c.content {
                    ComplexTypeContent::Seq(seq) => seq.elements.iter_mut().for_each(resolve),
                    ComplexTypeContent::Choice(choice) => choice.elements.iter_mut().for_each(resolve),
                    ComplexTypeContent::Selected(selected) => {
                        for case in &mut selected.cases {
                            case.elements.iter_mut().for_each(resolve);
                        }
                    },
                    ComplexTypeContent::Empty => {}
                },
                PacketContent::Simple(s) => {
                    for SimpleTypeContent::Restriction(r) in &mut s.contents {
                        if let Some(name) = names.get(&r.base) {
                            r.base.clone_from(name);
                        }
                    }
                },
                PacketContent::Include(..) => {}
            }
        }
    }

    pub fn class_name(&self) -> &String {
        &self.class_name
    }

    pub fn filename(&self) -> &String {
        &self.filename
    }

    pub fn type_(&self) -> &String {
        &self.type_
    }

    pub fn contents(&self) -> &[PacketContent] {
        &self.contents
    }

    pub fn contents_mut(&mut self) -> &mut Vec<PacketContent> {
        &mut self.contents
    }

    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }
}

impl ComplexType {
    pub fn new(
        name: String,
        content: ComplexTypeContent,
        doc: Option<String>,
        anonymous: bool,
        inline: bool
    ) -> Self {
        ComplexType{ name, content, doc, anonymous, inline }
    }

    pub fn name(&self) -> &String {
        &self.name
    }

    #[allow(dead_code)]
    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }

    pub fn content(&self) -> &ComplexTypeContent {
        &self.content
    }

    pub fn content_mut(&mut self) -> &mut ComplexTypeContent {
        &mut self.content
    }

    #[allow(dead_code)]
    pub fn anonymous(&self) -> bool {
        self.anonymous
    }

    pub fn inline(&self) -> bool {
        self.inline
    }
}

impl Sequence {
    pub fn new(
        occurs: Option<Occurs>,
        size_occurs: Option<String>,
        doc: Option<String>,
        inline: bool
    ) -> Self {
        Sequence{ elements: Vec::new(), occurs, size_occurs, doc, inline }
    }

    pub fn add_element(&mut self, element: Element) {
        self.elements.push(element);
    }

    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    pub fn elements_mut(&mut self) -> &mut [Element] {
        &mut self.elements
    }

    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }

    pub fn occurs(&self) -> &Option<Occurs> {
        &self.occurs
    }

    pub fn size_occurs(&self) -> &Option<String> {
        &self.size_occurs
    }

    pub fn inline(&self) -> bool {
        self.inline
    }

    #[allow(dead_code)]
    pub fn set_inline(&mut self, inline: bool) {
        self.inline = inline;
    }
}

impl Choice {
    pub fn new( occurs: Option<Occurs>, size_occurs: Option<String>
              , doc: Option<String>) -> Self {
        Choice{ elements: Vec::new(), occurs, size_occurs, doc, inline_seqs: ::std::collections::HashMap::new() }
    }

    pub fn add_element(&mut self, element: Element) {
        self.elements.push(element);
    }

    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    #[allow(dead_code)]
    pub fn elements_mut(&mut self) -> &mut [Element] {
        &mut self.elements
    }

    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }

    pub fn occurs(&self) -> &Option<Occurs> {
        &self.occurs
    }

    pub fn size_occurs(&self) -> &Option<String> {
        &self.size_occurs
    }

    pub fn inline_seqs(&self) -> &::std::collections::HashMap<String, Sequence> {
        &self.inline_seqs
    }

    pub fn add_inline_seqs(&mut self, name: String, seq: Sequence) {
        self.inline_seqs.insert(name, seq);
    }
}

impl Element {
    pub fn new(name: String, type_: String, id: u32
               , init: ElementInitValue
               , occurs: Option<Occurs>
               , size_occurs: Option<String>
               , doc: Option<String>
               , anonymous: bool
               , reference: bool
               , special_read_write: Option<String>
               , bits: Option<u32>
               , bitset: Option<Bitset>) -> Self {
        Element{ name, init, type_, id, occurs, size_occurs, doc
                 , anonymous, reference, enum_type: None,
                 is_defined: false, special_read_write, bits,
                 occur_is_defined: false, bitset, occurs_ref: None, occurs_bits: None }
    }
    
    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn reference(&self) -> bool {
        self.reference
    }

    pub fn id(&self) -> u32 {
        self.id
    }
    
    pub fn type_(&self) -> &String {
        &self.type_
    }

    pub fn occurs(&self) -> &Option<Occurs> {
        &self.occurs
    }

    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }

    pub fn init(&self) -> &ElementInitValue {
        &self.init
    }

    pub fn anonymous(&self) -> bool {
        self.anonymous
    }

    pub fn set_enum_type(&mut self, type_: String) {
        self.enum_type = Some(type_);
    }

    pub fn enum_type(&self) -> &Option<String> {
        &self.enum_type
    }

    pub fn set_is_defined(&mut self) {
        self.is_defined = true;
    }

    pub fn is_defined(&self) -> bool {
        self.is_defined
    }

    pub fn size_occurs(&self) -> &Option<String> {
        &self.size_occurs
    }

    pub fn read_write(&self) -> &Option<String> {
        &self.special_read_write
    }

    /// The earlier element of the same packet or sequence whose value is how
    /// many items this list has (`occursRef`). Writers write that element as
    /// the list's length.
    pub fn occurs_ref(&self) -> &Option<String> {
        &self.occurs_ref
    }

    pub fn set_occurs_ref(&mut self, occurs_ref: Option<String>) {
        self.occurs_ref = occurs_ref;
    }

    /// The earlier element of the same packet whose set bits under the mask
    /// (`occursMask`, as written) are how many items this list has
    /// (`occursBits`). Writers write exactly that many.
    pub fn occurs_bits(&self) -> &Option<(String, Option<String>)> {
        &self.occurs_bits
    }

    /// The mask of an `occursBits` list as a number, or why it is not one.
    pub fn occurs_mask(&self) -> Option<Result<u64, String>> {
        let (_, mask) = self.occurs_bits.as_ref()?;
        Some(match mask {
            None => Err(format!("{}: occursBits needs an occursMask", self.name)),
            Some(m) => {
                let m = m.trim();
                let parsed = match m.strip_prefix("0x").or_else(|| m.strip_prefix("0X")) {
                    Some(hex) => u64::from_str_radix(hex, 16),
                    None => m.parse(),
                };
                parsed.map_err(|_| format!("{}: occursMask {:?} is not a number", self.name, m))
            }
        })
    }

    pub fn set_occurs_bits(&mut self, occurs_bits: Option<(String, Option<String>)>) {
        self.occurs_bits = occurs_bits;
    }

    #[allow(dead_code)]
    pub fn set_read_write(&mut self, read_write: String) {
        self.special_read_write = Some(read_write);
    }

    pub fn bits(&self) -> Option<u32> {
        self.bits
    }

    #[allow(dead_code)]
    pub fn set_bits(&mut self, bits: u32) {
        self.bits = Some(bits);
    }

    pub fn bitset(&self) -> &Option<Bitset> {
        &self.bitset
    }

    pub fn bitset_mut(&mut self) -> &mut Option<Bitset> {
        &mut self.bitset
    }

    #[allow(dead_code)]
    pub fn set_bitset(&mut self, bitset: Bitset) {
        self.bitset = Some(bitset);
    }

    pub fn set_occur_is_defined(&mut self) {
        self.occur_is_defined = true;
    }

    pub fn occur_is_defined(&self) -> bool {
        self.occur_is_defined
    }
}

impl Bitset {
    pub fn new(size: u32, start: u32, name: String) -> Self {
        Self {size, start, name}
    }
}

impl SimpleType {
    pub fn new(name: String, doc: Option<String>) -> Self {
        SimpleType{ name: name.to_upper_camel_case(), xml_name: name, contents: Vec::new(), doc, scoped: false }
    }

    /// The name exactly as the XML writes it.
    pub fn xml_name(&self) -> &String {
        &self.xml_name
    }

    /// A scoped enumeration (`enum class` in C++).
    pub fn scoped(&self) -> bool {
        self.scoped
    }

    pub fn set_scoped(&mut self, scoped: bool) {
        self.scoped = scoped;
    }

    pub fn add_content(&mut self, content: SimpleTypeContent) {
        self.contents.push(content);
    }

    pub fn contents(&self) -> &[SimpleTypeContent] {
        &self.contents
    }

    pub fn name(&self) -> &String {
        &self.name
    }

    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }
}

impl Restriction {
    pub fn new(base: String, doc: Option<String> ) -> Self {
        Restriction{ base, contents: Vec::new(), doc }
    }

    pub fn add_content(&mut self, content: RestrictionContent) {
        self.contents.push(content);
    }

    pub fn contents(&self) -> &[RestrictionContent] {
        &self.contents
    }

    pub fn base(&self) -> &String {
        &self.base
    }

    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }
}


impl Enumeration {
    pub fn new(value: String, id: i64, doc: Option<String>) -> Self {
        Enumeration{ value, id, doc }
    }

    pub fn value(&self) -> &String {
        &self.value
    }

    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn doc(&self) -> &Option<String> {
        &self.doc
    }
}
