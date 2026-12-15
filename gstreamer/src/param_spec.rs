// Take a look at the license at the top of the repository in the LICENSE file.

use crate::ffi;
use glib::{ParamSpec, gobject_ffi, prelude::*, translate::*};

glib::wrapper! {
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[doc(alias = "GstParamSpecFraction")]
    pub struct ParamSpecFraction(Shared<ffi::GstParamSpecFraction>);

    match fn {
        ref => |ptr| gobject_ffi::g_param_spec_ref_sink(ptr as *mut gobject_ffi::GParamSpec),
        unref => |ptr| gobject_ffi::g_param_spec_unref(ptr as *mut gobject_ffi::GParamSpec),
        type_ => || ffi::gst_param_spec_fraction_get_type(),
    }
}

unsafe impl Send for ParamSpecFraction {}
unsafe impl Sync for ParamSpecFraction {}

impl std::ops::Deref for ParamSpecFraction {
    type Target = ParamSpec;

    #[inline]
    fn deref(&self) -> &Self::Target {
        unsafe { &*(self as *const ParamSpecFraction as *const ParamSpec) }
    }
}

unsafe impl ParamSpecType for ParamSpecFraction {}

impl HasParamSpec for crate::Fraction {
    type ParamSpec = ParamSpecFraction;

    type SetValue = crate::Fraction;
    type BuilderFn = for<'a> fn(&'a str) -> ParamSpecFractionBuilder<'a>;

    fn param_spec_builder() -> Self::BuilderFn {
        ParamSpecFraction::builder
    }
}

#[doc(hidden)]
impl FromGlibPtrFull<*mut gobject_ffi::GParamSpec> for ParamSpecFraction {
    #[inline]
    unsafe fn from_glib_full(ptr: *mut gobject_ffi::GParamSpec) -> Self {
        unsafe { from_glib_full(ptr as *mut ffi::GstParamSpecFraction) }
    }
}

impl ParamSpecFraction {
    #[doc(alias = "gst_param_spec_fraction")]
    pub fn builder(name: &str) -> ParamSpecFractionBuilder<'_> {
        assert_initialized_main_thread!();
        ParamSpecFractionBuilder::new(name)
    }

    unsafe fn new_unchecked<'a>(
        name: &str,
        nick: impl Into<Option<&'a str>>,
        blurb: impl Into<Option<&'a str>>,
        min: crate::Fraction,
        max: crate::Fraction,
        default: crate::Fraction,
        flags: glib::ParamFlags,
    ) -> glib::ParamSpec {
        unsafe {
            from_glib_none(ffi::gst_param_spec_fraction(
                name.to_glib_none().0,
                nick.into().to_glib_none().0,
                blurb.into().to_glib_none().0,
                min.numer(),
                min.denom(),
                max.numer(),
                max.denom(),
                default.numer(),
                default.denom(),
                flags.into_glib(),
            ))
        }
    }

    #[inline]
    pub fn minimum(&self) -> crate::Fraction {
        unsafe {
            let ptr = self.as_ptr();

            crate::Fraction::new((*ptr).min_num, (*ptr).min_den)
        }
    }

    #[inline]
    pub fn maximum(&self) -> crate::Fraction {
        unsafe {
            let ptr = self.as_ptr();

            crate::Fraction::new((*ptr).max_num, (*ptr).max_den)
        }
    }

    #[inline]
    pub fn default_value(&self) -> crate::Fraction {
        unsafe {
            let ptr = self.as_ptr();

            crate::Fraction::new((*ptr).def_num, (*ptr).def_den)
        }
    }

    #[inline]
    pub fn upcast(self) -> ParamSpec {
        unsafe {
            from_glib_full(
                IntoGlibPtr::<*mut ffi::GstParamSpecFraction>::into_glib_ptr(self)
                    as *mut gobject_ffi::GParamSpec,
            )
        }
    }

    #[inline]
    pub fn upcast_ref(&self) -> &ParamSpec {
        self
    }
}

#[derive(Default)]
#[must_use]
pub struct ParamSpecFractionBuilder<'a> {
    name: &'a str,
    nick: Option<&'a str>,
    blurb: Option<&'a str>,
    flags: glib::ParamFlags,
    build_hooks: BuildHooks,
    minimum: Option<crate::Fraction>,
    maximum: Option<crate::Fraction>,
    default_value: Option<crate::Fraction>,
}

impl<'a> ParamSpecFractionBuilder<'a> {
    fn new(name: &'a str) -> Self {
        assert_initialized_main_thread!();
        Self {
            name,
            ..Default::default()
        }
    }

    // rustdoc-stripper-ignore-next
    /// Default: `-i32::MAX/1`
    pub fn minimum(mut self, minimum: crate::Fraction) -> Self {
        self.minimum = Some(minimum);
        self
    }

    // rustdoc-stripper-ignore-next
    /// Default: `i32::MAX/1`
    pub fn maximum(mut self, maximum: crate::Fraction) -> Self {
        self.maximum = Some(maximum);
        self
    }

    // rustdoc-stripper-ignore-next
    /// Default: `0/1`
    pub fn default_value(mut self, default_value: crate::Fraction) -> Self {
        self.default_value = Some(default_value);
        self
    }

    #[must_use]
    pub fn build(self) -> ParamSpec {
        let pspec = unsafe {
            ParamSpecFraction::new_unchecked(
                self.name,
                self.nick.unwrap_or(self.name),
                self.blurb.unwrap_or(self.name),
                self.minimum
                    .unwrap_or_else(|| crate::Fraction::new(-i32::MAX, 1)),
                self.maximum
                    .unwrap_or_else(|| crate::Fraction::new(i32::MAX, 1)),
                self.default_value
                    .unwrap_or_else(|| crate::Fraction::new(0, 1)),
                self.flags,
            )
        };
        run_build_hooks(&pspec, self.build_hooks);

        pspec
    }
}

impl<'a> glib::prelude::ParamSpecBuilderExt<'a> for ParamSpecFractionBuilder<'a> {
    fn set_nick(&mut self, nick: Option<&'a str>) {
        self.nick = nick;
    }
    fn set_blurb(&mut self, blurb: Option<&'a str>) {
        self.blurb = blurb;
    }
    fn set_flags(&mut self, flags: glib::ParamFlags) {
        self.flags = flags;
    }
    fn current_flags(&self) -> glib::ParamFlags {
        self.flags
    }
    fn add_build_hook(&mut self, hook: impl FnOnce(&ParamSpec) + 'static) {
        self.build_hooks.push(Box::new(hook));
    }
}

glib::wrapper! {
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[doc(alias = "GstParamSpecArray")]
    pub struct ParamSpecArray(Shared<ffi::GstParamSpecArray>);

    match fn {
        ref => |ptr| gobject_ffi::g_param_spec_ref_sink(ptr as *mut gobject_ffi::GParamSpec),
        unref => |ptr| gobject_ffi::g_param_spec_unref(ptr as *mut gobject_ffi::GParamSpec),
        type_ => || ffi::gst_param_spec_array_get_type(),
    }
}

unsafe impl Send for ParamSpecArray {}
unsafe impl Sync for ParamSpecArray {}

impl std::ops::Deref for ParamSpecArray {
    type Target = ParamSpec;

    #[inline]
    fn deref(&self) -> &Self::Target {
        unsafe { &*(self as *const ParamSpecArray as *const ParamSpec) }
    }
}

unsafe impl ParamSpecType for ParamSpecArray {}

impl HasParamSpec for crate::Array {
    type ParamSpec = ParamSpecArray;

    type SetValue = crate::Array;
    type BuilderFn = for<'a> fn(&'a str) -> ParamSpecArrayBuilder<'a>;

    fn param_spec_builder() -> Self::BuilderFn {
        ParamSpecArray::builder
    }
}

#[doc(hidden)]
impl FromGlibPtrFull<*mut gobject_ffi::GParamSpec> for ParamSpecArray {
    #[inline]
    unsafe fn from_glib_full(ptr: *mut gobject_ffi::GParamSpec) -> Self {
        unsafe { from_glib_full(ptr as *mut ffi::GstParamSpecArray) }
    }
}

impl ParamSpecArray {
    #[doc(alias = "gst_param_spec_array")]
    pub fn builder(name: &str) -> ParamSpecArrayBuilder<'_> {
        assert_initialized_main_thread!();
        ParamSpecArrayBuilder::new(name)
    }

    unsafe fn new_unchecked<'a>(
        name: &str,
        nick: impl Into<Option<&'a str>>,
        blurb: impl Into<Option<&'a str>>,
        element_spec: Option<&glib::ParamSpec>,
        flags: glib::ParamFlags,
    ) -> glib::ParamSpec {
        unsafe {
            from_glib_none(ffi::gst_param_spec_array(
                name.to_glib_none().0,
                nick.into().to_glib_none().0,
                blurb.into().to_glib_none().0,
                element_spec.to_glib_none().0,
                flags.into_glib(),
            ))
        }
    }

    #[inline]
    pub fn element_spec(&self) -> Option<&ParamSpec> {
        unsafe {
            let ptr = self.as_ptr();

            if (*ptr).element_spec.is_null() {
                None
            } else {
                Some(glib::ParamSpec::from_glib_ptr_borrow(&(*ptr).element_spec))
            }
        }
    }

    #[inline]
    pub fn upcast(self) -> ParamSpec {
        unsafe {
            from_glib_full(
                IntoGlibPtr::<*mut ffi::GstParamSpecArray>::into_glib_ptr(self)
                    as *mut gobject_ffi::GParamSpec,
            )
        }
    }

    #[inline]
    pub fn upcast_ref(&self) -> &ParamSpec {
        self
    }
}

#[derive(Default)]
#[must_use]
pub struct ParamSpecArrayBuilder<'a> {
    name: &'a str,
    nick: Option<&'a str>,
    blurb: Option<&'a str>,
    flags: glib::ParamFlags,
    build_hooks: BuildHooks,
    element_spec: Option<&'a glib::ParamSpec>,
}

impl<'a> ParamSpecArrayBuilder<'a> {
    fn new(name: &'a str) -> Self {
        assert_initialized_main_thread!();
        Self {
            name,
            ..Default::default()
        }
    }

    // rustdoc-stripper-ignore-next
    /// Default: `None`
    pub fn element_spec(mut self, element_spec: impl Into<Option<&'a glib::ParamSpec>>) -> Self {
        self.element_spec = element_spec.into();
        self
    }

    #[must_use]
    pub fn build(self) -> ParamSpec {
        let pspec = unsafe {
            ParamSpecArray::new_unchecked(
                self.name,
                self.nick.unwrap_or(self.name),
                self.blurb.unwrap_or(self.name),
                self.element_spec,
                self.flags,
            )
        };
        run_build_hooks(&pspec, self.build_hooks);

        pspec
    }
}

impl<'a> glib::prelude::ParamSpecBuilderExt<'a> for ParamSpecArrayBuilder<'a> {
    fn set_nick(&mut self, nick: Option<&'a str>) {
        self.nick = nick;
    }
    fn set_blurb(&mut self, blurb: Option<&'a str>) {
        self.blurb = blurb;
    }
    fn set_flags(&mut self, flags: glib::ParamFlags) {
        self.flags = flags;
    }
    fn current_flags(&self) -> glib::ParamFlags {
        self.flags
    }
    fn add_build_hook(&mut self, hook: impl FnOnce(&ParamSpec) + 'static) {
        self.build_hooks.push(Box::new(hook));
    }
}

pub trait GstParamSpecBuilderExt<'a>: glib::prelude::ParamSpecBuilderExt<'a> {
    // rustdoc-stripper-ignore-next
    /// Mark the property as controllable
    fn controllable(self) -> Self {
        let flags = self.current_flags() | crate::PARAM_FLAG_CONTROLLABLE;
        self.flags(flags)
    }

    // rustdoc-stripper-ignore-next
    /// Mark the property as mutable in ready state
    fn mutable_ready(self) -> Self {
        let flags = self.current_flags() | crate::PARAM_FLAG_MUTABLE_READY;
        self.flags(flags)
    }

    // rustdoc-stripper-ignore-next
    /// Mark the property as mutable in paused state
    fn mutable_paused(self) -> Self {
        let flags = self.current_flags() | crate::PARAM_FLAG_MUTABLE_PAUSED;
        self.flags(flags)
    }

    // rustdoc-stripper-ignore-next
    /// Mark the property as mutable in playing state
    fn mutable_playing(self) -> Self {
        let flags = self.current_flags() | crate::PARAM_FLAG_MUTABLE_PLAYING;
        self.flags(flags)
    }

    #[cfg(feature = "v1_18")]
    // rustdoc-stripper-ignore-next
    /// Mark the property for showing the default value in the docs
    fn doc_show_default(self) -> Self {
        let flags = self.current_flags() | crate::PARAM_FLAG_DOC_SHOW_DEFAULT;
        self.flags(flags)
    }

    #[cfg(feature = "v1_18")]
    // rustdoc-stripper-ignore-next
    /// Mark the property for being only conditionally available
    fn conditionally_available(self) -> Self {
        let flags = self.current_flags() | crate::PARAM_FLAG_CONDITIONALLY_AVAILABLE;
        self.flags(flags)
    }

    #[cfg(feature = "v1_30")]
    #[cfg_attr(docsrs, doc(cfg(feature = "v1_30")))]
    fn untrusted_sensitive(self) -> Self {
        let flags = self.current_flags() | crate::PARAM_FLAG_UNTRUSTED_SENSITIVE;
        self.flags(flags)
    }

    #[cfg(feature = "v1_30")]
    #[cfg_attr(docsrs, doc(cfg(feature = "v1_30")))]
    // rustdoc-stripper-ignore-next
    /// Tag the property with a semantic kind, a structure named after one of the
    /// `PROP_KIND_*` constants with optional `PROP_KIND_FIELD_*` fields
    ///
    /// A kind can only be set once: if this is called more than once, the first kind is kept.
    #[doc(alias = "gst_param_spec_set_kind")]
    fn kind(mut self, kind: crate::Structure) -> Self {
        self.add_build_hook(move |pspec| unsafe {
            ffi::gst_param_spec_set_kind(pspec.to_glib_none().0, kind.into_glib_ptr());
        });
        self
    }
}

impl<'a, T: glib::prelude::ParamSpecBuilderExt<'a>> GstParamSpecBuilderExt<'a> for T {}

type BuildHooks = Vec<Box<dyn FnOnce(&ParamSpec)>>;

fn run_build_hooks(pspec: &ParamSpec, hooks: BuildHooks) {
    skip_assert_initialized!();

    for hook in hooks {
        hook(pspec);
    }
}

pub trait GstParamSpecExt: AsRef<ParamSpec> {
    // rustdoc-stripper-ignore-next
    /// Returns `true` if the property is controllable
    fn is_controllable(&self) -> bool {
        self.as_ref()
            .flags()
            .contains(crate::PARAM_FLAG_CONTROLLABLE)
    }

    // rustdoc-stripper-ignore-next
    /// Returns `true` if the property can be changed in ready state
    fn is_mutable_ready(&self) -> bool {
        self.as_ref()
            .flags()
            .contains(crate::PARAM_FLAG_MUTABLE_READY)
    }

    // rustdoc-stripper-ignore-next
    /// Returns `true` if the property can be changed in paused state
    fn is_mutable_paused(&self) -> bool {
        self.as_ref()
            .flags()
            .contains(crate::PARAM_FLAG_MUTABLE_PAUSED)
    }

    // rustdoc-stripper-ignore-next
    /// Returns `true` if the property can be changed in playing state
    fn is_mutable_playing(&self) -> bool {
        self.as_ref()
            .flags()
            .contains(crate::PARAM_FLAG_MUTABLE_PLAYING)
    }

    #[cfg(feature = "v1_30")]
    #[cfg_attr(docsrs, doc(cfg(feature = "v1_30")))]
    // rustdoc-stripper-ignore-next
    /// Returns the semantic kind of the property, if one was set
    #[doc(alias = "gst_param_spec_get_kind")]
    #[doc(alias = "get_kind")]
    fn kind(&self) -> Option<&crate::StructureRef> {
        unsafe {
            let kind = ffi::gst_param_spec_get_kind(self.as_ref().to_glib_none().0);
            if kind.is_null() {
                None
            } else {
                // A kind is never replaced or cleared, so it lives as long as the param spec
                Some(crate::StructureRef::from_glib_borrow(kind))
            }
        }
    }
}

impl<T> GstParamSpecExt for T where T: AsRef<ParamSpec> {}

#[cfg(feature = "v1_30")]
macro_rules! prop_kind_constants {
    ($($name:ident),+ $(,)?) => {
        pastey::paste! {
            $(
                #[cfg_attr(docsrs, doc(cfg(feature = "v1_30")))]
                #[doc(alias = "GST_" $name)]
                pub static $name: &glib::GStr =
                    unsafe { glib::GStr::from_utf8_with_nul_unchecked(ffi::[<GST_ $name>]) };
            )+
        }
    };
}

#[cfg(feature = "v1_30")]
prop_kind_constants!(
    PROP_KIND_BITRATE,
    PROP_KIND_COLOR,
    PROP_KIND_FONT,
    PROP_KIND_LOCATION,
    PROP_KIND_NETWORK,
    PROP_KIND_SECURITY,
    PROP_KIND_FIELD_EXTENSIONS,
    PROP_KIND_FIELD_MIMETYPES,
    PROP_KIND_FIELD_SUBTYPE,
    PROP_KIND_FIELD_UNIT,
    PROP_KIND_SUBTYPE_ARGB,
    PROP_KIND_SUBTYPE_DESC,
    PROP_KIND_SUBTYPE_DIRECTORY,
    PROP_KIND_SUBTYPE_HOSTNAME,
    PROP_KIND_SUBTYPE_PASSWORD,
    PROP_KIND_SUBTYPE_PATH,
    PROP_KIND_SUBTYPE_PATTERN,
    PROP_KIND_SUBTYPE_URI,
    PROP_KIND_UNIT_BITS_PER_SEC,
    PROP_KIND_UNIT_BYTES_PER_SEC,
    PROP_KIND_UNIT_KILOBITS_PER_SEC,
);

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_trait() {
        crate::init().unwrap();

        let pspec = ParamSpecFraction::builder("foo")
            .nick("Foo")
            .blurb("Foo Bar")
            .minimum((0, 1).into())
            .maximum((100, 1).into())
            .default_value((1, 1).into())
            .readwrite()
            .mutable_playing()
            .build();
        assert!(pspec.is_mutable_playing());
        assert!(!pspec.is_mutable_paused());
        assert!(!pspec.is_mutable_ready());
        assert!(!pspec.is_controllable());

        let pspec = glib::ParamSpecBoolean::builder("bar")
            .controllable()
            .mutable_ready()
            .mutable_paused()
            .build();
        assert!(pspec.is_controllable());
        assert!(pspec.is_mutable_ready());
        assert!(pspec.is_mutable_paused());
        assert!(!pspec.is_mutable_playing());
    }

    #[cfg(feature = "v1_30")]
    mod fake_element {
        use super::*;
        use crate::subclass::prelude::*;

        mod imp {
            use std::sync::OnceLock;

            use super::*;

            #[derive(Default)]
            pub struct FakeElement;

            #[glib::object_subclass]
            impl ObjectSubclass for FakeElement {
                const NAME: &'static str = "GstRsParamSpecKindFakeElement";
                type Type = super::FakeElement;
                type ParentType = crate::Element;
            }

            impl ObjectImpl for FakeElement {
                fn properties() -> &'static [glib::ParamSpec] {
                    static PROPERTIES: OnceLock<Vec<glib::ParamSpec>> = OnceLock::new();
                    PROPERTIES.get_or_init(|| {
                        vec![
                            glib::ParamSpecString::builder("location")
                                .kind(
                                    crate::Structure::builder(PROP_KIND_LOCATION)
                                        .field(PROP_KIND_FIELD_SUBTYPE, PROP_KIND_SUBTYPE_PATH)
                                        .build(),
                                )
                                .mutable_ready()
                                .build(),
                            glib::ParamSpecUInt::builder("bitrate")
                                .kind(
                                    crate::Structure::builder(PROP_KIND_BITRATE)
                                        .field(
                                            PROP_KIND_FIELD_UNIT,
                                            PROP_KIND_UNIT_KILOBITS_PER_SEC,
                                        )
                                        .build(),
                                )
                                .maximum(100_000)
                                .default_value(2_048)
                                .build(),
                            glib::ParamSpecEnum::builder_with_default(
                                "uri-type",
                                crate::URIType::Src,
                            )
                            .kind(crate::Structure::new_empty(PROP_KIND_NETWORK))
                            .nick("URI type")
                            .default_value(crate::URIType::Sink)
                            .build(),
                            ParamSpecFraction::builder("bitrate-ratio")
                                .kind(crate::Structure::new_empty(PROP_KIND_BITRATE))
                                .maximum((4, 1).into())
                                .build(),
                            ParamSpecArray::builder("locations")
                                .kind(crate::Structure::new_empty(PROP_KIND_LOCATION))
                                .element_spec(&glib::ParamSpecString::builder("location").build())
                                .build(),
                            glib::ParamSpecBoolean::builder("untagged").build(),
                        ]
                    })
                }
            }

            impl GstObjectImpl for FakeElement {}
            impl ElementImpl for FakeElement {}
        }

        glib::wrapper! {
            pub struct FakeElement(ObjectSubclass<imp::FakeElement>)
                @extends crate::Element, crate::Object;
        }

        #[test]
        fn kind() {
            crate::init().unwrap();

            let element = glib::Object::new::<FakeElement>();

            let location = element.find_property("location").unwrap();
            let kind = location.kind().unwrap();
            assert_eq!(kind.name(), PROP_KIND_LOCATION);
            assert_eq!(
                kind.get::<&str>(PROP_KIND_FIELD_SUBTYPE).unwrap(),
                PROP_KIND_SUBTYPE_PATH.as_str()
            );
            assert!(location.is_mutable_ready());

            let bitrate = element.find_property("bitrate").unwrap();
            let kind = bitrate.kind().unwrap();
            assert_eq!(kind.name(), PROP_KIND_BITRATE);
            assert_eq!(
                kind.get::<&str>(PROP_KIND_FIELD_UNIT).unwrap(),
                PROP_KIND_UNIT_KILOBITS_PER_SEC.as_str()
            );
            let bitrate = bitrate.downcast_ref::<glib::ParamSpecUInt>().unwrap();
            assert_eq!(bitrate.default_value(), 2_048);
            assert_eq!(bitrate.maximum(), 100_000);

            let uri_type = element.find_property("uri-type").unwrap();
            assert_eq!(uri_type.kind().unwrap().name(), PROP_KIND_NETWORK);
            assert_eq!(uri_type.nick(), "URI type");
            let uri_type = uri_type.downcast_ref::<glib::ParamSpecEnum>().unwrap();
            assert_eq!(
                uri_type.default_value::<crate::URIType>().unwrap(),
                crate::URIType::Sink
            );

            let bitrate_ratio = element.find_property("bitrate-ratio").unwrap();
            assert_eq!(bitrate_ratio.kind().unwrap().name(), PROP_KIND_BITRATE);
            let bitrate_ratio = bitrate_ratio.downcast_ref::<ParamSpecFraction>().unwrap();
            assert_eq!(bitrate_ratio.maximum(), crate::Fraction::new(4, 1));

            let locations = element.find_property("locations").unwrap();
            assert_eq!(locations.kind().unwrap().name(), PROP_KIND_LOCATION);
            let locations = locations.downcast_ref::<ParamSpecArray>().unwrap();
            assert_eq!(locations.element_spec().unwrap().name(), "location");

            assert!(element.find_property("untagged").unwrap().kind().is_none());
        }
    }
}
