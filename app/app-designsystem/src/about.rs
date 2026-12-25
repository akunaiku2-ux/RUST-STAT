//! Licence/attribution data for a future About screen, not a claim that the screen exists.

#[derive(Clone, Copy, Debug)]
pub struct AboutNotice {
    pub name: &'static str,
    pub source: &'static str,
    pub pin: &'static str,
    pub license: &'static str,
    pub attribution: &'static str,
    pub license_text: &'static str,
    pub notice_text: Option<&'static str>,
}

pub fn about_notice_data() -> [AboutNotice; 2] {
    [
        AboutNotice {
            name: "Fluent System Icons",
            source: "https://github.com/microsoft/fluentui-system-icons",
            pin: "acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331",
            license: "MIT",
            attribution: "Copyright (c) 2020 Microsoft Corporation; 180 unmodified SVG assets",
            license_text: include_str!("../assets/icons/LICENSE.fluent-system-icons.txt"),
            notice_text: Some(include_str!(
                "../assets/icons/LICENSE.fluent-system-icons-NOTICE.txt"
            )),
        },
        AboutNotice {
            name: "Inter (Nalar wordmark outlines only)",
            source: "https://github.com/rsms/inter",
            pin: "353b61b9f4430d5f420d56605a6e7993e0941470",
            license: "SIL OFL 1.1",
            attribution: "Copyright (c) 2016 The Inter Project Authors; wght=600, opsz=32 outlines",
            license_text: include_str!("../../nalar-identity/LICENSE.Inter.txt"),
            notice_text: None,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::about_notice_data;

    #[test]
    fn about_data_contains_both_asset_and_identity_notices() {
        let notices = about_notice_data();
        assert_eq!(notices.len(), 2);
        for notice in notices {
            assert!(!notice.name.is_empty());
            assert!(!notice.source.is_empty());
            assert_eq!(notice.pin.len(), 40);
            assert!(!notice.attribution.is_empty());
            assert!(notice.license_text.len() > 500);
        }
        assert!(notices[0].notice_text.is_some());
        assert!(notices[1].license_text.contains("SIL OPEN FONT LICENSE"));
    }
}
