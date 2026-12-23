//! The generic checks of the variable type guard (A.7.5): the request against the descriptor of
//! its method. Methods add their own checks in `Method::validate`.

use std::collections::HashSet;

use serde_json::Value;
use stat_contract::{
    ErrorCode, Issue, MethodDescriptor, MethodRequest, OptionSpec, OptionType, Slot,
    ValidationReport,
};
use stat_data::DatasetView;

/// Checks a request and returns it with every option of the method filled in.
pub(crate) fn check(
    descriptor: &MethodDescriptor,
    data: &DatasetView<'_>,
    request: &MethodRequest,
) -> (ValidationReport, MethodRequest) {
    let mut report = ValidationReport::new();
    if !descriptor.profiles_supported.contains(&request.profile) {
        report.push(invalid(
            "Metode ini belum mendukung profil yang dipilih.",
            "The method does not support the chosen profile.",
        ));
    }
    if data.n_rows() == 0 {
        report.push(Issue::error(
            ErrorCode::NotEnoughObs,
            "Tidak ada baris untuk dianalisis.",
            "There are no rows to analyse.",
        ));
    }
    check_roles(descriptor, data, request, &mut report);
    let request = fill_options(descriptor, request, &mut report);
    (report, request)
}

fn check_roles(
    descriptor: &MethodDescriptor,
    data: &DatasetView<'_>,
    request: &MethodRequest,
    report: &mut ValidationReport,
) {
    for (key, columns) in &request.roles {
        if !columns.is_empty() && !descriptor.slots.iter().any(|slot| slot.key == *key) {
            let issue = invalid(
                "Metode ini tidak memakai peran tersebut.",
                "The method has no such role.",
            );
            report.push(issue.with_slot(key));
        }
    }
    for slot in &descriptor.slots {
        check_slot(slot, request.role(&slot.key), data, report);
    }
}

fn check_slot(
    slot: &Slot,
    columns: &[String],
    data: &DatasetView<'_>,
    report: &mut ValidationReport,
) {
    let (label_id, label_en) = (&slot.label_id, &slot.label_en);
    if columns.is_empty() {
        if slot.required {
            let issue = invalid(
                format!("Pilih variabel untuk {label_id}."),
                format!("Choose a variable for {label_en}."),
            );
            report.push(issue.with_slot(&slot.key));
        }
        return;
    }
    let (min, count) = (slot.min, columns.len());
    if count < min as usize {
        let issue = invalid(
            format!("{label_id} memerlukan paling sedikit {min} variabel."),
            format!("{label_en} needs at least {min} variables."),
        );
        report.push(issue.with_slot(&slot.key));
    }
    if let Some(max) = slot.max.filter(|&max| count > max as usize) {
        let issue = invalid(
            format!("{label_id} menerima paling banyak {max} variabel."),
            format!("{label_en} takes at most {max} variables."),
        );
        report.push(issue.with_slot(&slot.key));
    }
    let mut seen = HashSet::new();
    for name in columns {
        let issue = if seen.insert(name) {
            check_column(slot, name, data)
        } else {
            Some(invalid(
                format!("Variabel {name} dipilih dua kali."),
                format!("Variable {name} is chosen twice."),
            ))
        };
        if let Some(issue) = issue {
            report.push(issue.with_slot(&slot.key).with_column(name));
        }
    }
}

fn check_column(slot: &Slot, name: &str, data: &DatasetView<'_>) -> Option<Issue> {
    let Some(column) = data.column(name) else {
        return Some(invalid(
            format!("Variabel {name} tidak ada."),
            format!("There is no variable {name}."),
        ));
    };
    let (label_id, label_en) = (&slot.label_id, &slot.label_en);
    let accepts = &slot.accepts;
    if !accepts.dtypes.is_empty() && !accepts.dtypes.contains(&column.dtype()) {
        return Some(Issue::error(
            ErrorCode::TypeMismatch,
            format!("Tipe variabel {name} tidak cocok untuk {label_id}."),
            format!("The type of {name} does not fit {label_en}."),
        ));
    }
    if !accepts.measures.is_empty() && !accepts.measures.contains(&column.measure()) {
        return Some(Issue::error(
            ErrorCode::TypeMismatch,
            format!("Skala pengukuran variabel {name} tidak cocok untuk {label_id}."),
            format!("The level of measurement of {name} does not fit {label_en}."),
        ));
    }
    None
}

/// The request with every option of the descriptor, from the request or the default of its
/// profile. Options that the method does not have are reported and left out.
fn fill_options(
    descriptor: &MethodDescriptor,
    request: &MethodRequest,
    report: &mut ValidationReport,
) -> MethodRequest {
    for key in request.options.keys() {
        if !descriptor.options.iter().any(|option| option.key == *key) {
            report.push(invalid(
                format!("Opsi {key} tidak dikenal."),
                format!("Unknown option {key}."),
            ));
        }
    }
    let mut filled = request.clone();
    filled.options = descriptor
        .options
        .iter()
        .map(|option| {
            let default = option.default_for(request.profile);
            let value = request.options.get(&option.key).unwrap_or(default);
            if !fits(option, value) {
                report.push(invalid(
                    format!("Nilai opsi {} tidak sah.", option.label_id),
                    format!("Invalid value for {}.", option.label_en),
                ));
            }
            (option.key.clone(), value.clone())
        })
        .collect();
    filled
}

/// Whether a value suits an option; `null` suits an option whose default is `null`.
pub(crate) fn fits(option: &OptionSpec, value: &Value) -> bool {
    if value.is_null() {
        return option.default.is_null();
    }
    let in_range =
        |x: f64| option.min.is_none_or(|min| x >= min) && option.max.is_none_or(|max| x <= max);
    match option.kind {
        OptionType::Bool => value.is_boolean(),
        OptionType::Int => {
            (value.is_i64() || value.is_u64()) && value.as_f64().is_some_and(in_range)
        }
        OptionType::Float => value.as_f64().is_some_and(in_range),
        OptionType::Enum => value
            .as_str()
            .is_some_and(|text| option.choices.iter().any(|choice| choice == text)),
        OptionType::String => value.is_string(),
        _ => false,
    }
}

fn invalid(message_id: impl Into<String>, message_en: impl Into<String>) -> Issue {
    Issue::error(ErrorCode::InvalidRequest, message_id, message_en)
}
