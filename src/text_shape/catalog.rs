use super::{Face, LazyLock};
// Variant names are stable project-file identifiers. Group by style for the picker.
macro_rules! asset {
    ($file:literal) => {
        include_bytes!(concat!("../../assets/fonts/", $file)).as_slice()
    };
}
macro_rules! catalog {($( $id:ident,$label:literal,$section:literal,$bytes:expr; )*)=>{
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash,serde::Serialize,serde::Deserialize)]pub enum Typeface{$($id,)*}
impl Default for Typeface{fn default()->Self{Self::Hack}}
impl Typeface{pub const ALL:[Self;20]=[$(Self::$id,)*];pub fn name(self)->&'static str{match self{$(Self::$id=>$label,)*}}pub fn section(self)->&'static str{match self{$(Self::$id=>$section,)*}}pub(super) fn face(self)->&'static Face<'static>{match self{$(Self::$id=>{static FACE:LazyLock<Face<'static>>=LazyLock::new(||Face::parse($bytes,0).expect($label));&FACE},)*}}}}
}
catalog! {
Ubuntu,"Ubuntu Light","font_sans",epaint_default_fonts::UBUNTU_LIGHT;
RubikBold,"Rubik Bold","font_sans",asset!("Rubik-Bold.ttf");
LatoBlack,"Lato Black","font_sans",asset!("Lato-Black.ttf");
CarlitoItalic,"Carlito Italic","font_sans",asset!("Carlito-Italic.ttf");
DejaVuSerif,"DejaVu Serif","font_serif",asset!("DejaVuSerif.ttf");
NotoSerifBold,"Noto Serif Bold","font_serif",asset!("NotoSerif-Bold.ttf");
CaladeaItalic,"Caladea Italic","font_serif",asset!("Caladea-Italic.ttf");
OldStandard,"Old Standard TT","font_serif",asset!("OldStandardTT-Regular.ttf");
Slabo,"Slabo 27px","font_serif",asset!("Slabo27px-Regular.ttf");
Kalam,"Kalam","font_hand",asset!("Kalam-Regular.ttf");
IndieFlower,"Indie Flower","font_hand",asset!("IndieFlower-Regular.ttf");
Itim,"Itim","font_hand",asset!("Itim-Regular.ttf");
PermanentMarker,"Permanent Marker","font_hand",asset!("PermanentMarker-Regular.ttf");
FredokaOne,"Fredoka One","font_display",asset!("FredokaOne-Regular.ttf");
CaesarDressing,"Caesar Dressing","font_display",asset!("CaesarDressing-Regular.ttf");
Skranji,"Skranji","font_display",asset!("Skranji-Regular.ttf");
BebasNeue,"Bebas Neue","font_display",asset!("BebasNeue-Regular.ttf");
Mountains,"Mountains of Christmas","font_display",asset!("MountainsofChristmas-Bold.ttf");
LiberationMono,"Liberation Mono Italic","font_tech",asset!("LiberationMono-Italic.ttf");
Hack,"Hack Regular","font_tech",epaint_default_fonts::HACK_REGULAR;
}
