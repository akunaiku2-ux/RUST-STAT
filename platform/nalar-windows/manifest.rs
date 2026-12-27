//! The Nalar application manifest, generated as deterministic UTF-8 XML by Rust.

use crate::res::ResourceError;

/// Windows 10 and Windows 11 share this supported-OS identifier.
pub const WINDOWS_10_AND_11_ID: &str = "{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}";

/// Process manifest for the portable Nalar executable.
pub const TEXT: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n",
    "<assembly xmlns=\"urn:schemas-microsoft-com:asm.v1\" manifestVersion=\"1.0\">\n",
    "  <description>Nalar statistical desktop application</description>\n",
    "  <dependency>\n",
    "    <dependentAssembly>\n",
    "      <assemblyIdentity type=\"win32\" name=\"Microsoft.Windows.Common-Controls\" ",
    "version=\"6.0.0.0\" processorArchitecture=\"*\" ",
    "publicKeyToken=\"6595b64144ccf1df\" language=\"*\"/>\n",
    "    </dependentAssembly>\n",
    "  </dependency>\n",
    "  <trustInfo xmlns=\"urn:schemas-microsoft-com:asm.v3\">\n",
    "    <security>\n",
    "      <requestedPrivileges>\n",
    "        <requestedExecutionLevel level=\"asInvoker\" uiAccess=\"false\"/>\n",
    "      </requestedPrivileges>\n",
    "    </security>\n",
    "  </trustInfo>\n",
    "  <compatibility xmlns=\"urn:schemas-microsoft-com:compatibility.v1\">\n",
    "    <application>\n",
    "      <supportedOS Id=\"{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}\"/>\n",
    "    </application>\n",
    "  </compatibility>\n",
    "  <application xmlns=\"urn:schemas-microsoft-com:asm.v3\">\n",
    "    <windowsSettings>\n",
    "      <dpiAware xmlns=\"http://schemas.microsoft.com/SMI/2005/WindowsSettings\">true/pm</dpiAware>\n",
    "      <dpiAwareness xmlns=\"http://schemas.microsoft.com/SMI/2016/WindowsSettings\">",
    "PerMonitorV2, PerMonitor</dpiAwareness>\n",
    "      <longPathAware xmlns=\"http://schemas.microsoft.com/SMI/2016/WindowsSettings\">true</longPathAware>\n",
    "      <activeCodePage xmlns=\"http://schemas.microsoft.com/SMI/2019/WindowsSettings\">UTF-8</activeCodePage>\n",
    "    </windowsSettings>\n",
    "  </application>\n",
    "</assembly>\n",
);

/// Parses the complete XML on every Windows build, rather than assuming a static string is valid.
pub fn validate() -> Result<(), ResourceError> {
    if !TEXT.contains(WINDOWS_10_AND_11_ID) {
        return Err(ResourceError::new(
            "Nalar manifest lacks the Windows 10/11 supportedOS ID",
        ));
    }
    roxmltree::Document::parse(TEXT)
        .map(|_| ())
        .map_err(|error| ResourceError::new(format!("invalid Nalar manifest XML: {error}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_is_well_formed_and_has_every_required_setting() {
        validate().expect("well-formed manifest");
        for required in [
            "Microsoft.Windows.Common-Controls",
            "version=\"6.0.0.0\"",
            "level=\"asInvoker\"",
            "uiAccess=\"false\"",
            WINDOWS_10_AND_11_ID,
            "PerMonitorV2, PerMonitor",
            "<longPathAware",
            ">true</longPathAware>",
            "<activeCodePage",
            ">UTF-8</activeCodePage>",
        ] {
            assert!(TEXT.contains(required), "manifest lacks {required}");
        }
        assert!(!TEXT.contains("<!DOCTYPE"));
        assert!(TEXT.ends_with("</assembly>\n"));
    }
}
