use std::fs::File;
use std::path::PathBuf;
use codegen::Codegen;
use ::{flat_ast, writer};

mod codegen_definitions;
mod codegen_header;
mod codegen_source;

#[cfg(test)]
mod tests_selected;

/// The members `elem` stands for: itself, or the elements of the branches
/// of the selector choice it is.
pub(crate) fn members<'p>(packet: &'p flat_ast::Packet, elem: &'p flat_ast::Element) -> Vec<&'p flat_ast::Element> {
    match ::selected::selected_type(packet, elem.type_()) {
        Some(selected) => selected.members(),
        None => vec![elem]
    }
}

pub struct Generator {
    output_header: PathBuf,
    output_source: PathBuf
}

impl Generator {
    pub fn new(args: &CppArgs) -> Self {
        Self{
            output_header: args.output_header_folder.clone().into(),
            output_source: args.output_source_folder.clone().into()
        }
    }
}

impl Generator {
    /// Writes `<name>.h` with the enumerations and constants of
    /// `definitions`, and a `<name>.cpp` that includes it.
    pub fn generate_definitions(&self, version: &str, definitions: &flat_ast::Definitions) -> Result<(), failure::Error> {
        let header = self.output_header.join(format!("{}.h", definitions.name()));
        let mut writer = writer::Writer::new(File::create(&header)?);
        codegen_definitions::CodeDefinitionsGenerator::new(&mut writer, version.to_string()).generate(definitions)?;
        std::fs::write(self.output_source.join(format!("{}.cpp", definitions.name())), codegen_definitions::source(definitions))?;
        Ok(())
    }
}

impl Codegen for Generator {
    fn generate(&mut self, version: &str, packet: &flat_ast::Packet) -> Result<(), failure::Error> {
        let header_output = File::create(self.output_header.to_str().unwrap().to_owned() + &format!("/{}.h", packet.filename()))?;
        debug!("header {:?}", header_output);
        let mut writer = writer::Writer::new(header_output);
        let mut codegen = codegen_header::CodeHeaderGenerator::new(&mut writer, version.to_string());
        codegen.generate(&packet)?;
        let source_output = File::create(self.output_source.to_str().unwrap().to_owned() + &format!("/{}.cpp", packet.filename()))?;
        debug!("source {:?}", source_output);
        let mut writer = writer::Writer::new(source_output);
        let mut codegen = codegen_source::CodeSourceGenerator::new(&mut writer);
        codegen.generate(&packet)?;
        Ok(())
    }
}

#[derive(clap::Args, Debug)]
#[command(name="cpp")]
pub struct CppArgs {
    #[arg(long)]
    output_header_folder: String,
    #[arg(long)]
    output_source_folder: String
}

#[cfg(test)]
mod tests {
    use crate::{flat_ast::Packet, writer::Writer};
    use super::{codegen_definitions, codegen_header, codegen_source};

    struct StringWriter {
        output: String
    }

    impl StringWriter {
        fn new() -> Self {
            Self { output: String::new() }
        }
    }

    impl std::io::Write for StringWriter {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.output += std::str::from_utf8(buf).unwrap();
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Into<String> for StringWriter {
        fn into(self) -> String {
            self.output
        }
    }

    fn call_header(packet: &Packet) -> std::io::Result<String> {
        let writer = StringWriter::new();
        let mut writer = Writer::new(writer);
        let mut codegen = codegen_header::CodeHeaderGenerator::new(&mut writer, "0".to_string());
        codegen.generate(packet)?;
        Ok(writer.into().into())
    }

    fn parse_packet(xml: &str) -> Packet {
        let packet = match ::schema::Reader::load_document(std::io::Cursor::new(xml.as_bytes().to_vec())).unwrap() {
            ::schema::ast::Document::Packet(packet) => packet,
            other => panic!("{:?}", other),
        };
        let packet = ::flatten::flatten(std::path::Path::new("."), &packet).unwrap();
        ::graph_passes::run(packet).unwrap()
    }

    fn call_source(xml: &str) -> String {
        let packet = parse_packet(xml);
        let mut writer = Writer::new(StringWriter::new());
        codegen_source::CodeSourceGenerator::new(&mut writer).generate(&packet).unwrap();
        writer.into().into()
    }

    #[test]
    fn packet_enum_references_use_the_generated_name() {
        let xml = r#"<packet ePacketType = "PAKCS_TEST">
            <simpleType name = "AAAA">
                <restriction base = "uint8_t">
                    <enumeration value = "ONE" id = "1" />
                </restriction>
            </simpleType>
            <element name = "mode" type = "AAAA" />
        </packet>"#;
        let header = call_header(&parse_packet(xml)).unwrap();
        assert!(header.contains("enum Aaaa : uint8_t"), "{}", header);
        assert!(header.contains("Aaaa mode{};"), "{}", header);
        let source = call_source(xml);
        assert!(source.contains("CliTest::Aaaa CliTest::get_mode()"), "{}", source);
        assert!(source.contains("mode = static_cast<Aaaa>(mode_temp);"), "{}", source);
        assert!(source.contains("writer.set_uint8_t(mode)"), "{}", source);
    }

    #[test]
    fn a_sequence_can_refer_to_a_later_simple_type_by_its_xml_name() {
        let xml = r#"<packet ePacketType = "PAKCS_TEST">
            <complexType name = "Entry">
                <sequence>
                    <element name = "rank" type = "rank_id" default = "rank_id::FIRST" />
                </sequence>
            </complexType>
            <simpleType name = "rank_id">
                <restriction base = "uint16_t">
                    <enumeration value = "FIRST" id = "1" />
                </restriction>
            </simpleType>
            <element name = "entry" type = "Entry" />
        </packet>"#;
        let header = call_header(&parse_packet(xml)).unwrap();
        assert!(header.contains("RankId rank = RankId::FIRST;"), "{}", header);
        let source = call_source(xml);
        assert!(source.contains("writer.set_uint16_t(rank)"), "{}", source);
        assert!(source.contains("rank = static_cast<RankId>(rank_temp);"), "{}", source);
    }

    #[test]
    fn an_enum_in_a_union_s_bitfields_is_named_with_its_packet() {
        let xml = r#"<packet ePacketType = "PAKCS_HOTBAR_SET_ICON_REQ">
            <complexType name = "HotbarIcon">
                <choice>
                    <sequence inline = "true">
                        <element name = "icon_type" type = "HotbarIconType" bits = "5" />
                        <element name = "icon_id" type = "uint16_t" bits = "11" />
                    </sequence>
                    <element name = "icon_data" type = "uint16_t" default = "0" />
                </choice>
            </complexType>
            <simpleType name = "HotbarIconType">
                <restriction base = "uint16_t">
                    <enumeration value = "ITEM" id = "1" />
                </restriction>
            </simpleType>
            <element name = "icon" type = "HotbarIcon" />
        </packet>"#;
        let source = call_source(xml);
        // Outside the class, a return type is not looked up in it.
        assert!(
            source.contains("CliHotbarSetIconReq::HotbarIconType CliHotbarSetIconReq::HotbarIcon::get_icon_type() const {"),
            "{}",
            source
        );
    }

    #[test]
    fn a_list_counted_by_bits_reads_and_writes_that_many() {
        let xml = r#"<packet ePacketType = "PAKWC_MOB_CHAR">
            <element name = "status_flag" type = "uint32_t" />
            <element name = "status_values" type = "int16_t" occurs = "unbounded" occursBits = "status_flag" occursMask = "0x3D0" />
            <element name = "name" type = "std::string" />
        </packet>"#;
        let source = call_source(xml);
        let wanted = [
            // Read: the set bits of the flag under the mask.
            "auto size = std::bitset<64>(static_cast<uint64_t>(status_flag) & 0x3d0).count();",
            "while (size-- > 0) {",
            // Write: exactly that many, missing ones as defaults.
            "const size_t count = std::bitset<64>(static_cast<uint64_t>(status_flag) & 0x3d0).count();",
            "for (size_t index = 0; index < count; ++index) {",
            "!writer.set_int16_t(index < status_values.size() ? status_values[index] : int16_t{})",
        ];
        let mut rest = source.as_str();
        for needle in wanted {
            let at = rest.find(needle).unwrap_or_else(|| panic!("{:?} not found in order in:\n{}", needle, source));
            rest = &rest[at + needle.len()..];
        }
    }

    #[test]
    fn an_enum_in_a_type_is_read_written_and_sized_as_its_base() {
        let xml = r#"<packet ePacketType = "PAKWC_CLAN">
            <simpleType name = "ClanRank">
                <restriction base = "uint8_t">
                    <enumeration value = "PENALTY" id = "0" />
                    <enumeration value = "MASTER" />
                </restriction>
            </simpleType>
            <complexType name = "ClanId">
                <sequence>
                    <element name = "id" type = "uint32_t" />
                    <element name = "rank" type = "ClanRank" />
                </sequence>
            </complexType>
            <element name = "clan" type = "ClanId" />
        </packet>"#;
        let source = call_source(xml);
        let wanted = [
            "bool SrvClan::ClanId::write(CRoseBasePolicy& writer) const {",
            "if (!writer.set_uint8_t(rank)) {",
            "bool SrvClan::ClanId::read(CRoseReader& reader) {",
            "uint8_t rank_temp;",
            "if (!reader.get_uint8_t(rank_temp)) {",
            "return false;",
            "rank = static_cast<ClanRank>(rank_temp);",
            "constexpr size_t SrvClan::ClanId::size() {",
            "size += sizeof(ClanRank); // rank",
        ];
        let mut rest = source.as_str();
        for needle in wanted {
            let at = rest.find(needle).unwrap_or_else(|| panic!("{:?} not found in order in:\n{}", needle, source));
            rest = &rest[at + needle.len()..];
        }
        assert!(!source.contains("iserialize(rank)"), "{}", source);
    }

    #[test]
    fn empty_packet() {
        let packet = Packet::new("PAKCS_PACKET".to_owned(), None);
        let result = call_header(&packet);
        assert!(result.is_ok());
    }

    #[test]
    fn definitions_are_a_header_of_enums_and_constants() {
        let xml = r#"<definitions name = "packet_type">
            <documentation>Packet type ids.</documentation>
            <simpleType name = "ePacketType" scoped = "true">
                <restriction base = "uint16_t">
                    <enumeration value = "PAKSTART" id = "0x700" />
                    <enumeration value = "PAKCS_ALIVE" id = "0x700"><documentation>still there</documentation></enumeration>
                    <enumeration value = "PAKSS_ERROR" />
                </restriction>
            </simpleType>
            <constant name = "MAX_STAT" type = "uint32_t" value = "300" />
            <constant name = "TAB_SIZE" type = "uint8_t" value = "0x1E" />
            <constant name = "DROP_RANGE" type = "float" value = "50" />
        </definitions>"#;
        let d = match ::schema::Reader::load_document(std::io::Cursor::new(xml.as_bytes().to_vec())).unwrap() {
            ::schema::ast::Document::Definitions(d) => ::flatten::flatten_definitions(&d),
            other => panic!("{:?}", other),
        };
        let mut writer = Writer::new(StringWriter::new());
        codegen_definitions::CodeDefinitionsGenerator::new(&mut writer, "0".to_string()).generate(&d).unwrap();
        let header: String = writer.into().into();
        let expected = [
            "#pragma once",
            "// Packet type ids.",
            "#include <cstdint>",
            "namespace RoseCommon {",
            "enum class ePacketType : uint16_t {",
            "    PAKSTART = 1792,",
            "    // still there",
            "    PAKCS_ALIVE = 1792,",
            "    PAKSS_ERROR = 1793,",
            "};",
            "constexpr uint32_t MAX_STAT = 300;",
            "constexpr uint8_t TAB_SIZE = 0x1E;",
            "constexpr float DROP_RANGE = 50.0f;",
            "}",
        ];
        let mut rest = header.as_str();
        for line in expected {
            let at = rest.find(line).unwrap_or_else(|| panic!("{:?} not found in order in:\n{}", line, header));
            rest = &rest[at + line.len()..];
        }
        assert_eq!(codegen_definitions::source(&d), "#include \"packet_type.h\"\n");
    }
}
