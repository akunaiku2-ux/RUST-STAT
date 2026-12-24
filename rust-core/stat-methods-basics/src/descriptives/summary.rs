//! `general.descriptives.summary`: means, spread, shape and percentiles of numeric variables.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column};

use super::{
    PROFILES, Unit, check_percentiles, hyndman_fan, interval_table, joanes_gill, percentile_table,
    percentiles, percentiles_option, rule, rule_option, shape_option, shape_table, summary_table,
};
use crate::frame::{
    check_numeric, groups, level, level_option, listwise, missing_option, numeric_slot, result_of,
    split_cells, split_columns, variable, w,
};

const SLOT: &str = "variables";

pub(crate) struct Summary;

impl Method for Summary {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.descriptives.summary",
            "Statistik deskriptif",
            "Descriptive statistics",
        )
        .with_description(
            "Meringkas variabel numerik: jumlah kasus, rata-rata dengan interval kepercayaan, sebaran, \
             kemencengan, kurtosis, dan persentil.",
            "Summarises numeric variables: number of cases, mean with confidence interval, spread, \
             skewness, kurtosis and percentiles.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(SLOT, "Variabel", "Variables"))
        .with_option(level_option())
        .with_option(percentiles_option("25, 50, 75"))
        .with_option(missing_option("pairwise"))
        .with_option(rule_option())
        .with_option(shape_option())
        .with_reference(joanes_gill())
        .with_reference(hyndman_fan())
        .with_verification(
            VerificationLevel::Certified,
            &[
                "NIST StRD univariate summary statistics: NumAcc1 to NumAcc4, Mavro, Michelso",
                "Stata manual, summarize: variable mpg of auto",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = check_numeric(cx, request.role(SLOT), SLOT);
        check_percentiles(request, &mut report);
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let percents = percentiles(request)?;
        let names = request.role(SLOT);
        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let steps = (groups.len() * names.len()).max(1);
        let mut units = Vec::with_capacity(steps);
        for group in &groups {
            let complete = if listwise(request) {
                Some(group.complete(names)?)
            } else {
                None
            };
            for name in names {
                cx.check_cancelled()?;
                cx.progress((90 * units.len() / steps) as u8, "variables");
                let usable = |row: usize| complete.as_ref().is_none_or(|rows| rows[row]);
                let label = variable(&cx.data, name);
                let mut lead = split_cells(&group.split);
                lead.push(Cell::Words(label.clone()));
                units.push(Unit::new(
                    lead,
                    label,
                    group.values(name, |_| true, usable)?,
                ));
            }
        }
        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("variable", w("Variabel", "Variable")));
        result.push(summary_table(&units, &lead));
        result.push(interval_table(&units, &lead, level(request)));
        result.push(shape_table(&units, &lead, request));
        if !percents.is_empty() {
            result.push(percentile_table(&units, &lead, &percents, rule(request)));
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stat_contract::Profile;

    #[test]
    fn the_profiles_differ_in_percentiles_and_shape() {
        let descriptor = Summary.descriptor();
        let default = |key: &str, profile| {
            let option = descriptor.options.iter().find(|option| option.key == key);
            option.expect("an option").default_for(profile).clone()
        };
        assert_eq!(default("quantile_rule", Profile::Neutral), "type_8");
        assert_eq!(default("quantile_rule", Profile::Spss), "type_6");
        assert_eq!(default("quantile_rule", Profile::Stata), "type_2");
        assert_eq!(default("shape", Profile::Stata), "moment");
    }
}
