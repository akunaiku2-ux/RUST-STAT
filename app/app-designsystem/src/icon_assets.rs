use super::icon::{IconId, IconSize, IconStyle};

/// Compile-time presence check for every typed asset variant.
pub(super) fn asset_data(id: IconId, size: IconSize, style: IconStyle) -> &'static [u8] {
    match (id, size, style) {
        (IconId::Table, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_table_16_regular.svg")[..]
        }
        (IconId::Table, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_table_16_filled.svg")[..]
        }
        (IconId::Table, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_table_20_regular.svg")[..]
        }
        (IconId::Table, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_table_20_filled.svg")[..]
        }
        (IconId::Table, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_table_24_regular.svg")[..]
        }
        (IconId::Table, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_table_24_filled.svg")[..]
        }
        (IconId::Calculator, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_calculator_16_regular.svg")[..]
        }
        (IconId::Calculator, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_calculator_16_filled.svg")[..]
        }
        (IconId::Calculator, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_calculator_20_regular.svg")[..]
        }
        (IconId::Calculator, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_calculator_20_filled.svg")[..]
        }
        (IconId::Calculator, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_calculator_24_regular.svg")[..]
        }
        (IconId::Calculator, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_calculator_24_filled.svg")[..]
        }
        (IconId::Cube, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_cube_16_regular.svg")[..]
        }
        (IconId::Cube, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_cube_16_filled.svg")[..]
        }
        (IconId::Cube, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_cube_20_regular.svg")[..]
        }
        (IconId::Cube, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_cube_20_filled.svg")[..]
        }
        (IconId::Cube, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_cube_24_regular.svg")[..]
        }
        (IconId::Cube, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_cube_24_filled.svg")[..]
        }
        (IconId::DocumentData, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_document_data_16_regular.svg")[..]
        }
        (IconId::DocumentData, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_document_data_16_filled.svg")[..]
        }
        (IconId::DocumentData, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_document_data_20_regular.svg")[..]
        }
        (IconId::DocumentData, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_document_data_20_filled.svg")[..]
        }
        (IconId::DocumentData, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_document_data_24_regular.svg")[..]
        }
        (IconId::DocumentData, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_document_data_24_filled.svg")[..]
        }
        (IconId::Settings, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_settings_16_regular.svg")[..]
        }
        (IconId::Settings, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_settings_16_filled.svg")[..]
        }
        (IconId::Settings, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_settings_20_regular.svg")[..]
        }
        (IconId::Settings, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_settings_20_filled.svg")[..]
        }
        (IconId::Settings, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_settings_24_regular.svg")[..]
        }
        (IconId::Settings, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_settings_24_filled.svg")[..]
        }
        (IconId::Add, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_add_16_regular.svg")[..]
        }
        (IconId::Add, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_add_16_filled.svg")[..]
        }
        (IconId::Add, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_add_20_regular.svg")[..]
        }
        (IconId::Add, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_add_20_filled.svg")[..]
        }
        (IconId::Add, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_add_24_regular.svg")[..]
        }
        (IconId::Add, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_add_24_filled.svg")[..]
        }
        (IconId::DocumentAdd, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_document_add_16_regular.svg")[..]
        }
        (IconId::DocumentAdd, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_document_add_16_filled.svg")[..]
        }
        (IconId::DocumentAdd, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_document_add_20_regular.svg")[..]
        }
        (IconId::DocumentAdd, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_document_add_20_filled.svg")[..]
        }
        (IconId::DocumentAdd, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_document_add_24_regular.svg")[..]
        }
        (IconId::DocumentAdd, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_document_add_24_filled.svg")[..]
        }
        (IconId::Dismiss, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_dismiss_16_regular.svg")[..]
        }
        (IconId::Dismiss, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_dismiss_16_filled.svg")[..]
        }
        (IconId::Dismiss, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_dismiss_20_regular.svg")[..]
        }
        (IconId::Dismiss, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_dismiss_20_filled.svg")[..]
        }
        (IconId::Dismiss, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_dismiss_24_regular.svg")[..]
        }
        (IconId::Dismiss, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_dismiss_24_filled.svg")[..]
        }
        (IconId::Checkmark, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_checkmark_16_regular.svg")[..]
        }
        (IconId::Checkmark, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_checkmark_16_filled.svg")[..]
        }
        (IconId::Checkmark, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_checkmark_20_regular.svg")[..]
        }
        (IconId::Checkmark, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_checkmark_20_filled.svg")[..]
        }
        (IconId::Checkmark, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_checkmark_24_regular.svg")[..]
        }
        (IconId::Checkmark, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_checkmark_24_filled.svg")[..]
        }
        (IconId::ChevronDown, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_down_16_regular.svg")[..]
        }
        (IconId::ChevronDown, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_down_16_filled.svg")[..]
        }
        (IconId::ChevronDown, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_down_20_regular.svg")[..]
        }
        (IconId::ChevronDown, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_down_20_filled.svg")[..]
        }
        (IconId::ChevronDown, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_down_24_regular.svg")[..]
        }
        (IconId::ChevronDown, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_down_24_filled.svg")[..]
        }
        (IconId::ChevronRight, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_right_16_regular.svg")[..]
        }
        (IconId::ChevronRight, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_right_16_filled.svg")[..]
        }
        (IconId::ChevronRight, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_right_20_regular.svg")[..]
        }
        (IconId::ChevronRight, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_right_20_filled.svg")[..]
        }
        (IconId::ChevronRight, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_right_24_regular.svg")[..]
        }
        (IconId::ChevronRight, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_chevron_right_24_filled.svg")[..]
        }
        (IconId::ArrowLeft, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_left_16_regular.svg")[..]
        }
        (IconId::ArrowLeft, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_left_16_filled.svg")[..]
        }
        (IconId::ArrowLeft, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_left_20_regular.svg")[..]
        }
        (IconId::ArrowLeft, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_left_20_filled.svg")[..]
        }
        (IconId::ArrowLeft, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_left_24_regular.svg")[..]
        }
        (IconId::ArrowLeft, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_left_24_filled.svg")[..]
        }
        (IconId::Search, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_search_16_regular.svg")[..]
        }
        (IconId::Search, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_search_16_filled.svg")[..]
        }
        (IconId::Search, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_search_20_regular.svg")[..]
        }
        (IconId::Search, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_search_20_filled.svg")[..]
        }
        (IconId::Search, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_search_24_regular.svg")[..]
        }
        (IconId::Search, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_search_24_filled.svg")[..]
        }
        (IconId::Filter, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_filter_16_regular.svg")[..]
        }
        (IconId::Filter, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_filter_16_filled.svg")[..]
        }
        (IconId::Filter, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_filter_20_regular.svg")[..]
        }
        (IconId::Filter, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_filter_20_filled.svg")[..]
        }
        (IconId::Filter, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_filter_24_regular.svg")[..]
        }
        (IconId::Filter, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_filter_24_filled.svg")[..]
        }
        (IconId::Save, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_save_16_regular.svg")[..]
        }
        (IconId::Save, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_save_16_filled.svg")[..]
        }
        (IconId::Save, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_save_20_regular.svg")[..]
        }
        (IconId::Save, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_save_20_filled.svg")[..]
        }
        (IconId::Save, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_save_24_regular.svg")[..]
        }
        (IconId::Save, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_save_24_filled.svg")[..]
        }
        (IconId::FolderOpen, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_folder_open_16_regular.svg")[..]
        }
        (IconId::FolderOpen, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_folder_open_16_filled.svg")[..]
        }
        (IconId::FolderOpen, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_folder_open_20_regular.svg")[..]
        }
        (IconId::FolderOpen, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_folder_open_20_filled.svg")[..]
        }
        (IconId::FolderOpen, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_folder_open_24_regular.svg")[..]
        }
        (IconId::FolderOpen, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_folder_open_24_filled.svg")[..]
        }
        (IconId::Play, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_play_16_regular.svg")[..]
        }
        (IconId::Play, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_play_16_filled.svg")[..]
        }
        (IconId::Play, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_play_20_regular.svg")[..]
        }
        (IconId::Play, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_play_20_filled.svg")[..]
        }
        (IconId::Play, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_play_24_regular.svg")[..]
        }
        (IconId::Play, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_play_24_filled.svg")[..]
        }
        (IconId::Stop, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_stop_16_regular.svg")[..]
        }
        (IconId::Stop, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_stop_16_filled.svg")[..]
        }
        (IconId::Stop, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_stop_20_regular.svg")[..]
        }
        (IconId::Stop, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_stop_20_filled.svg")[..]
        }
        (IconId::Stop, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_stop_24_regular.svg")[..]
        }
        (IconId::Stop, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_stop_24_filled.svg")[..]
        }
        (IconId::ArrowUndo, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_undo_16_regular.svg")[..]
        }
        (IconId::ArrowUndo, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_undo_16_filled.svg")[..]
        }
        (IconId::ArrowUndo, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_undo_20_regular.svg")[..]
        }
        (IconId::ArrowUndo, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_undo_20_filled.svg")[..]
        }
        (IconId::ArrowUndo, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_undo_24_regular.svg")[..]
        }
        (IconId::ArrowUndo, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_undo_24_filled.svg")[..]
        }
        (IconId::ArrowRedo, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_redo_16_regular.svg")[..]
        }
        (IconId::ArrowRedo, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_redo_16_filled.svg")[..]
        }
        (IconId::ArrowRedo, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_redo_20_regular.svg")[..]
        }
        (IconId::ArrowRedo, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_redo_20_filled.svg")[..]
        }
        (IconId::ArrowRedo, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_redo_24_regular.svg")[..]
        }
        (IconId::ArrowRedo, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_arrow_redo_24_filled.svg")[..]
        }
        (IconId::Copy, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_copy_16_regular.svg")[..]
        }
        (IconId::Copy, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_copy_16_filled.svg")[..]
        }
        (IconId::Copy, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_copy_20_regular.svg")[..]
        }
        (IconId::Copy, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_copy_20_filled.svg")[..]
        }
        (IconId::Copy, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_copy_24_regular.svg")[..]
        }
        (IconId::Copy, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_copy_24_filled.svg")[..]
        }
        (IconId::Edit, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_edit_16_regular.svg")[..]
        }
        (IconId::Edit, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_edit_16_filled.svg")[..]
        }
        (IconId::Edit, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_edit_20_regular.svg")[..]
        }
        (IconId::Edit, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_edit_20_filled.svg")[..]
        }
        (IconId::Edit, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_edit_24_regular.svg")[..]
        }
        (IconId::Edit, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_edit_24_filled.svg")[..]
        }
        (IconId::Delete, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_delete_16_regular.svg")[..]
        }
        (IconId::Delete, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_delete_16_filled.svg")[..]
        }
        (IconId::Delete, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_delete_20_regular.svg")[..]
        }
        (IconId::Delete, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_delete_20_filled.svg")[..]
        }
        (IconId::Delete, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_delete_24_regular.svg")[..]
        }
        (IconId::Delete, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_delete_24_filled.svg")[..]
        }
        (IconId::Info, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_info_16_regular.svg")[..]
        }
        (IconId::Info, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_info_16_filled.svg")[..]
        }
        (IconId::Info, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_info_20_regular.svg")[..]
        }
        (IconId::Info, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_info_20_filled.svg")[..]
        }
        (IconId::Info, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_info_24_regular.svg")[..]
        }
        (IconId::Info, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_info_24_filled.svg")[..]
        }
        (IconId::Warning, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_warning_16_regular.svg")[..]
        }
        (IconId::Warning, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_warning_16_filled.svg")[..]
        }
        (IconId::Warning, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_warning_20_regular.svg")[..]
        }
        (IconId::Warning, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_warning_20_filled.svg")[..]
        }
        (IconId::Warning, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_warning_24_regular.svg")[..]
        }
        (IconId::Warning, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_warning_24_filled.svg")[..]
        }
        (IconId::ErrorCircle, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_error_circle_16_regular.svg")[..]
        }
        (IconId::ErrorCircle, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_error_circle_16_filled.svg")[..]
        }
        (IconId::ErrorCircle, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_error_circle_20_regular.svg")[..]
        }
        (IconId::ErrorCircle, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_error_circle_20_filled.svg")[..]
        }
        (IconId::ErrorCircle, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_error_circle_24_regular.svg")[..]
        }
        (IconId::ErrorCircle, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_error_circle_24_filled.svg")[..]
        }
        (IconId::MoreHorizontal, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_more_horizontal_16_regular.svg")[..]
        }
        (IconId::MoreHorizontal, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_more_horizontal_16_filled.svg")[..]
        }
        (IconId::MoreHorizontal, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_more_horizontal_20_regular.svg")[..]
        }
        (IconId::MoreHorizontal, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_more_horizontal_20_filled.svg")[..]
        }
        (IconId::MoreHorizontal, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_more_horizontal_24_regular.svg")[..]
        }
        (IconId::MoreHorizontal, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_more_horizontal_24_filled.svg")[..]
        }
        (IconId::PanelLeft, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_panel_left_16_regular.svg")[..]
        }
        (IconId::PanelLeft, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_panel_left_16_filled.svg")[..]
        }
        (IconId::PanelLeft, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_panel_left_20_regular.svg")[..]
        }
        (IconId::PanelLeft, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_panel_left_20_filled.svg")[..]
        }
        (IconId::PanelLeft, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_panel_left_24_regular.svg")[..]
        }
        (IconId::PanelLeft, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_panel_left_24_filled.svg")[..]
        }
        (IconId::ZoomIn, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_in_16_regular.svg")[..]
        }
        (IconId::ZoomIn, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_in_16_filled.svg")[..]
        }
        (IconId::ZoomIn, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_in_20_regular.svg")[..]
        }
        (IconId::ZoomIn, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_in_20_filled.svg")[..]
        }
        (IconId::ZoomIn, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_in_24_regular.svg")[..]
        }
        (IconId::ZoomIn, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_in_24_filled.svg")[..]
        }
        (IconId::ZoomOut, IconSize::Dense, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_out_16_regular.svg")[..]
        }
        (IconId::ZoomOut, IconSize::Dense, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_out_16_filled.svg")[..]
        }
        (IconId::ZoomOut, IconSize::Button, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_out_20_regular.svg")[..]
        }
        (IconId::ZoomOut, IconSize::Button, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_out_20_filled.svg")[..]
        }
        (IconId::ZoomOut, IconSize::Navigation, IconStyle::Regular) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_out_24_regular.svg")[..]
        }
        (IconId::ZoomOut, IconSize::Navigation, IconStyle::Filled) => {
            &include_bytes!("../assets/icons/ic_fluent_zoom_out_24_filled.svg")[..]
        }
    }
}
