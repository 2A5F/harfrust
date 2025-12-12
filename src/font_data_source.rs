use read_fonts::{types::Tag, FontData};

/// Wrap read_fonts::TableProvider
pub trait FontDataSource<'a> {
    /// Wrap read_fonts::TableProvider
    fn data_for_tag(&self, tag: Tag) -> Option<FontData<'a>>;
}

impl<'a> read_fonts::TableProvider<'a> for dyn FontDataSource<'a> {
    fn data_for_tag(&self, tag: Tag) -> Option<FontData<'a>> {
        self.data_for_tag(tag)
    }
}
impl<'a> read_fonts::TableProvider<'a> for &dyn FontDataSource<'a> {
    fn data_for_tag(&self, tag: Tag) -> Option<FontData<'a>> {
        (**self).data_for_tag(tag)
    }
}

impl<'a, T: read_fonts::TableProvider<'a>> FontDataSource<'a> for T {
    fn data_for_tag(&self, tag: Tag) -> Option<FontData<'a>> {
        self.data_for_tag(tag)
    }
}
