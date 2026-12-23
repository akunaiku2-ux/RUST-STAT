//! Round trips through the file libraries of ADR CORE-0001. They show that each library builds and
//! works on every CI lane, and they catch regressions when a version changes.

use std::io::{Cursor, Read, Write};
use std::sync::Arc;

#[test]
fn csv_with_semicolons() {
    let mut writer = csv::WriterBuilder::new()
        .delimiter(b';')
        .from_writer(Vec::new());
    writer.write_record(["name", "score"]).expect("header");
    writer.write_record(["a;b", "1,5"]).expect("row");
    let bytes = writer.into_inner().expect("bytes");
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b';')
        .from_reader(bytes.as_slice());
    let rows: Vec<csv::StringRecord> = reader.records().map(|row| row.expect("record")).collect();
    assert_eq!(rows, [csv::StringRecord::from(vec!["a;b", "1,5"])]);
}

#[test]
fn legacy_text_encodings() {
    // 0x80 is the euro sign in Windows-1252, a control character in Latin-1.
    let (latin, _, failed) = encoding_rs::WINDOWS_1252.decode(b"\x805");
    assert_eq!((latin.as_ref(), failed), ("€5", false));
    // Excel's "Unicode Text" export is UTF-16LE with a byte order mark.
    let utf16 = [0xff, 0xfe, b'o', 0, b'k', 0];
    let (text, encoding, failed) = encoding_rs::UTF_8.decode(&utf16);
    assert_eq!((text.as_ref(), failed), ("ok", false));
    assert_eq!(encoding, encoding_rs::UTF_16LE);
}

#[test]
fn xlsx_written_and_read() {
    use calamine::{Data, Reader, Xlsx};

    let mut workbook = rust_xlsxwriter::Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.write_string(0, 0, "income").expect("header");
    sheet.write_number(1, 0, 2_500.5).expect("value");
    let bytes = workbook.save_to_buffer().expect("workbook");

    let mut xlsx: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).expect("open");
    let range = xlsx.worksheet_range("Sheet1").expect("sheet");
    assert_eq!(
        range.get_value((0, 0)),
        Some(&Data::String("income".into()))
    );
    assert_eq!(range.get_value((1, 0)), Some(&Data::Float(2_500.5)));
}

#[test]
fn zip_archive_with_deflate() {
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    writer.start_file("model.json", options).expect("entry");
    writer.write_all(br#"{"version":1}"#).expect("content");
    let bytes = writer.finish().expect("archive").into_inner();

    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("open");
    let mut content = String::new();
    archive
        .by_name("model.json")
        .expect("entry")
        .read_to_string(&mut content)
        .expect("read");
    assert_eq!(content, r#"{"version":1}"#);
}

/// Zstandard is the one common codec without a pure Rust implementation in `parquet`.
#[test]
fn parquet_with_every_pure_rust_codec() {
    use parquet::basic::{BrotliLevel, Compression, GzipLevel};
    use parquet::column::reader::ColumnReader;
    use parquet::column::writer::ColumnWriter;
    use parquet::data_type::ByteArray;
    use parquet::file::properties::WriterProperties;
    use parquet::file::reader::{FileReader, RowGroupReader};
    use parquet::file::serialized_reader::SerializedFileReader;
    use parquet::file::writer::SerializedFileWriter;
    use parquet::schema::parser::parse_message_type;

    let schema = Arc::new(
        parse_message_type("message data { REQUIRED DOUBLE x; OPTIONAL BYTE_ARRAY s (STRING); }")
            .expect("schema"),
    );
    for codec in [
        Compression::UNCOMPRESSED,
        Compression::SNAPPY,
        Compression::GZIP(GzipLevel::default()),
        Compression::BROTLI(BrotliLevel::default()),
        Compression::LZ4,
        Compression::LZ4_RAW,
    ] {
        let properties = Arc::new(WriterProperties::builder().set_compression(codec).build());
        let mut writer =
            SerializedFileWriter::new(Vec::new(), schema.clone(), properties).expect("writer");
        let mut group = writer.next_row_group().expect("row group");
        while let Some(mut column) = group.next_column().expect("column") {
            match column.untyped() {
                ColumnWriter::DoubleColumnWriter(doubles) => {
                    doubles
                        .write_batch(&[1.5, 2.5], None, None)
                        .expect("doubles");
                }
                ColumnWriter::ByteArrayColumnWriter(strings) => {
                    // The second value is missing.
                    strings
                        .write_batch(&[ByteArray::from("a")], Some(&[1, 0]), None)
                        .expect("strings");
                }
                _ => panic!("unexpected column type"),
            }
            column.close().expect("close column");
        }
        group.close().expect("close row group");
        let bytes = writer.into_inner().expect("footer");

        let reader = SerializedFileReader::new(bytes::Bytes::from(bytes)).expect("reader");
        let group = reader.get_row_group(0).expect("row group");
        let ColumnReader::DoubleColumnReader(mut doubles) = group.get_column_reader(0).expect("x")
        else {
            panic!("x is not a double column");
        };
        let mut x = Vec::new();
        doubles
            .read_records(10, None, None, &mut x)
            .expect("read x");
        assert_eq!(x, [1.5, 2.5], "{codec:?}");
        let ColumnReader::ByteArrayColumnReader(mut strings) =
            group.get_column_reader(1).expect("s")
        else {
            panic!("s is not a byte array column");
        };
        let (mut levels, mut s) = (Vec::new(), Vec::new());
        strings
            .read_records(10, Some(&mut levels), None, &mut s)
            .expect("read s");
        assert_eq!(levels, [1, 0], "{codec:?}");
        assert_eq!(s, [ByteArray::from("a")], "{codec:?}");
    }
}

#[test]
fn spss_with_labels_and_user_missing_values() {
    use ambers::{Compression, MissingSpec, SpssMetadata, Value};
    use arrow::array::{Array, Float64Array, StringViewArray};
    use arrow::datatypes::{DataType, Field, Schema};
    use arrow::record_batch::RecordBatch;

    let schema = Arc::new(Schema::new(vec![
        Field::new("age", DataType::Float64, true),
        Field::new("city", DataType::Utf8View, true),
    ]));
    let ages = Float64Array::from(vec![Some(31.0), None, Some(99.0)]);
    let cities = StringViewArray::from(vec!["Bireuen", "Peusangan", "Lhokseumawe"]);
    let batch = RecordBatch::try_new(schema.clone(), vec![Arc::new(ages), Arc::new(cities)])
        .expect("batch");
    let mut metadata = SpssMetadata::from_arrow_schema(&schema);
    metadata
        .variable_labels
        .insert("age".into(), "Age in years".into());
    metadata.variable_value_labels.insert(
        "age".into(),
        [(Value::Numeric(99.0), "refused".to_string())]
            .into_iter()
            .collect(),
    );
    metadata
        .variable_missing_values
        .insert("age".into(), vec![MissingSpec::Value(99.0)]);

    // Bytecode is the usual `.sav`; zlib is `.zsav`.
    for compression in [Compression::Bytecode, Compression::Zlib] {
        let mut file = Cursor::new(Vec::new());
        ambers::write_sav_to_writer(&mut file, &batch, &metadata, compression, None)
            .expect("write");
        file.set_position(0);
        let (read, info) = ambers::read_sav_from_reader(file).expect("read");

        let ages = read.column(0).as_any().downcast_ref::<Float64Array>();
        let ages = ages.expect("numbers");
        assert_eq!(ages.value(0), 31.0);
        assert!(ages.is_null(1), "system-missing");
        assert_eq!(ages.value(2), 99.0, "user-missing values keep their code");
        let cities = read.column(1).as_any().downcast_ref::<StringViewArray>();
        assert_eq!(cities.expect("strings").value(2), "Lhokseumawe");
        assert_eq!(info.label("age"), Some("Age in years"));
        let labels = info.value_labels("age").expect("value labels");
        assert_eq!(
            labels.get(&Value::Numeric(99.0)).map(String::as_str),
            Some("refused")
        );
        assert!(matches!(
            info.variable_missing_values["age"][..],
            [MissingSpec::Value(code)] if code == 99.0
        ));
    }
}

/// `dta` 0.6 reads value labels but offers no public way to create them, so task C-005 writes
/// Stata files with its own code and checks them with this reader (ADR CORE-0001).
#[test]
fn stata_with_tagged_missing_values() {
    use dta::stata::dta::byte_order::ByteOrder;
    use dta::stata::dta::dta_reader::DtaReader;
    use dta::stata::dta::dta_writer::DtaWriter;
    use dta::stata::dta::header::Header;
    use dta::stata::dta::release::Release;
    use dta::stata::dta::schema::Schema;
    use dta::stata::dta::value::Value;
    use dta::stata::dta::variable::Variable;
    use dta::stata::dta::variable_type::VariableType;
    use dta::stata::missing_value::MissingValue;
    use dta::stata::stata_double::StataDouble;

    let values = [
        StataDouble::Present(1.5),
        StataDouble::Missing(MissingValue::System),
        StataDouble::Missing(MissingValue::A),
    ];
    let header = Header::builder(Release::V118, ByteOrder::LittleEndian).build();
    let schema = Schema::builder()
        .add_variable(Variable::builder(VariableType::Double, "income").format("%10.2f"))
        .build()
        .expect("schema");
    let mut records = DtaWriter::new()
        .from_writer(Cursor::new(Vec::new()))
        .write_header(header)
        .expect("header")
        .write_schema(schema)
        .expect("schema")
        .into_record_writer()
        .expect("records");
    for value in values {
        records
            .write_record(&[Value::Double(value)])
            .expect("record");
    }
    let bytes = records
        .into_long_string_writer()
        .expect("long strings")
        .into_value_label_writer()
        .expect("value labels")
        .finish()
        .expect("file")
        .into_inner();

    let mut characteristics = DtaReader::new()
        .from_reader(Cursor::new(bytes))
        .read_header()
        .expect("header")
        .read_schema()
        .expect("schema");
    characteristics.skip_to_end().expect("characteristics");
    let mut records = characteristics.into_record_reader().expect("records");
    let mut read = Vec::new();
    while let Some(record) = records.read_record().expect("record") {
        match record.values() {
            [Value::Double(value)] => read.push(*value),
            other => panic!("unexpected row {other:?}"),
        }
    }
    assert_eq!(read, values);
}

/// SmartPLS project files (`.splsm`) are XML.
#[test]
fn xml_elements_and_attributes() {
    use quick_xml::events::Event;

    let xml = r#"<model><variable name="trust &amp; care" type="latent"/></model>"#;
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut found = Vec::new();
    loop {
        match reader.read_event().expect("event") {
            Event::Empty(element) if element.name().as_ref() == "variable" => {
                for attribute in element.attributes() {
                    let attribute = attribute.expect("attribute");
                    let value = attribute
                        .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                        .expect("value");
                    found.push((attribute.key.as_ref().to_string(), value.into_owned()));
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    let expected = [("name", "trust & care"), ("type", "latent")];
    assert_eq!(
        found,
        expected.map(|(key, value)| (key.to_string(), value.to_string()))
    );
}
