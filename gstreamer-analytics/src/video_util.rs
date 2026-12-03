// Take a look at the license at the top of the repository in the LICENSE file.

use crate::ffi;
use glib::translate::*;

use std::{fmt, sync::LazyLock};

pub static VIDEO_ERROR_QUARK: LazyLock<glib::Quark> =
    LazyLock::new(|| unsafe { from_glib(ffi::gst_analytics_video_error_quark()) });

#[repr(transparent)]
#[doc(alias = "GstAnalyticsVideoTensorLayout")]
pub struct VideoTensorLayout(ffi::GstAnalyticsVideoTensorLayout);

unsafe impl Send for VideoTensorLayout {}
unsafe impl Sync for VideoTensorLayout {}

impl VideoTensorLayout {
    #[doc(alias = "gst_analytics_video_tensor_layout_from_caps")]
    pub fn from_caps(dims: &[usize], structure: &gst::StructureRef) -> Result<Self, glib::Error> {
        skip_assert_initialized!();
        unsafe {
            let mut out = std::mem::MaybeUninit::uninit();
            let mut error = std::ptr::null_mut();

            let res = from_glib(ffi::gst_analytics_video_tensor_layout_from_caps(
                dims.as_ptr(),
                dims.len(),
                structure.as_ptr(),
                out.as_mut_ptr(),
                &mut error,
            ));

            if res {
                Ok(Self(out.assume_init()))
            } else {
                Err(from_glib_full(error))
            }
        }
    }

    #[doc(alias = "gst_analytics_video_tensor_layout_from_dims")]
    pub fn from_dims(dims: &[usize]) -> Result<Self, glib::Error> {
        skip_assert_initialized!();
        unsafe {
            let mut out = std::mem::MaybeUninit::uninit();
            let mut error = std::ptr::null_mut();

            let res = from_glib(ffi::gst_analytics_video_tensor_layout_from_dims(
                dims.as_ptr(),
                dims.len(),
                out.as_mut_ptr(),
                &mut error,
            ));

            if res {
                Ok(Self(out.assume_init()))
            } else {
                Err(from_glib_full(error))
            }
        }
    }

    pub fn format(&self) -> gst_video::VideoFormat {
        unsafe { from_glib(self.0.format) }
    }

    pub fn width(&self) -> i32 {
        self.0.width
    }

    pub fn height(&self) -> i32 {
        self.0.height
    }

    pub fn channels(&self) -> i32 {
        self.0.channels
    }

    pub fn planar(&self) -> bool {
        unsafe { from_glib(self.0.planar) }
    }

    pub fn batch_dim(&self) -> i32 {
        self.0.batch_dim
    }
    pub fn channels_dim(&self) -> i32 {
        self.0.channels_dim
    }
    pub fn height_dim(&self) -> i32 {
        self.0.height_dim
    }
    pub fn width_dim(&self) -> i32 {
        self.0.width_dim
    }
}

impl fmt::Debug for VideoTensorLayout {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("VideoTensorLayout")
            .field("format", &self.format())
            .field("width", &self.width())
            .field("height", &self.height())
            .field("channels", &self.channels())
            .field("planar", &self.planar())
            .field("batch_dim", &self.batch_dim())
            .field("channels_dim", &self.channels_dim())
            .field("height_dim", &self.height_dim())
            .field("width_dim", &self.width_dim())
            .finish()
    }
}

#[doc(alias = "gst_analytics_video_format_guess")]
pub fn video_format_guess(
    base_format: gst_video::VideoFormat,
    data_type: crate::TensorDataType,
) -> Result<gst_video::VideoFormat, glib::Error> {
    skip_assert_initialized!();
    unsafe {
        let mut out = std::mem::MaybeUninit::uninit();
        let mut error = std::ptr::null_mut();

        let res = from_glib(ffi::gst_analytics_video_format_guess(
            base_format.into_glib(),
            data_type.into_glib(),
            out.as_mut_ptr(),
            &mut error,
        ));

        if res {
            let out_format = gst_video::VideoFormat::from_glib(out.assume_init());
            Ok(out_format)
        } else {
            Err(from_glib_full(error))
        }
    }
}

#[doc(alias = "gst_analytics_video_scales_offsets_are_identity")]
pub fn video_scales_offsets_are_identity(
    scales: &[f64],
    offsets: &[f64],
    data_type: crate::TensorDataType,
) -> bool {
    skip_assert_initialized!();
    assert_eq!(scales.len(), offsets.len());

    let channels = scales.len();
    unsafe {
        from_glib(ffi::gst_analytics_video_scales_offsets_are_identity(
            scales.as_ptr(),
            offsets.as_ptr(),
            channels as u32,
            data_type.into_glib(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Taken from subset of monorepo unit tests:
    // gstreamer/subprojects/gst-plugins-bad/tests/check/libs/analyticsvideoutils.c

    #[test]
    fn layout_from_dims_2d_is_gray8() {
        gst::init().unwrap();

        let dims = [4, 4];
        let layout = VideoTensorLayout::from_dims(&dims).unwrap();

        assert_eq!(layout.format(), gst_video::VideoFormat::Gray8);
        assert_eq!(layout.height(), 4);
        assert_eq!(layout.width(), 4);
        assert_eq!(layout.channels(), 1);
        assert!(!layout.planar());
        assert_eq!(layout.batch_dim(), -1);
        assert_eq!(layout.channels_dim(), -1);
    }

    #[test]
    fn layout_from_dims_rejects_out_of_range_dims_count() {
        gst::init().unwrap();

        let dims1 = [4];
        let dims5 = [1, 2, 3, 4, 5];

        let error = VideoTensorLayout::from_dims(&dims1).unwrap_err();
        assert_ne!(error.as_ptr(), std::ptr::null_mut());
        assert_eq!(error.domain(), *VIDEO_ERROR_QUARK);
        assert_eq!(error.code(), crate::VideoError::UnsupportedDims.into_glib());

        let error = VideoTensorLayout::from_dims(&dims5).unwrap_err();
        assert_ne!(error.as_ptr(), std::ptr::null_mut());
        assert_eq!(error.domain(), *VIDEO_ERROR_QUARK);
        assert_eq!(error.code(), crate::VideoError::UnsupportedDims.into_glib());
    }

    #[test]
    fn layout_from_caps_resolves_declared_format() {
        gst::init().unwrap();

        let dims = [4, 8, 3];
        let caps = gst::Caps::builder("video/x-raw")
            .field("format", "RGB")
            .build();
        let structure = caps.structure(0).unwrap();

        let layout = VideoTensorLayout::from_caps(&dims, structure).unwrap();
        assert_eq!(layout.format(), gst_video::VideoFormat::Rgb);
        assert_eq!(layout.height(), 4);
        assert_eq!(layout.width(), 8);
        assert_eq!(layout.channels(), 3);
    }

    #[test]
    fn layout_from_caps_no_format_field_is_unknown() {
        gst::init().unwrap();

        let dims = [4, 8, 3];
        let caps = gst::Caps::builder("video/x-raw").build();
        let structure = caps.structure(0).unwrap();

        let layout = VideoTensorLayout::from_caps(&dims, structure).unwrap();
        assert_eq!(layout.format(), gst_video::VideoFormat::Unknown);
    }

    #[test]
    fn layout_from_caps_rejects_non_tensor_like_formats() {
        gst::init().unwrap();

        let formats = [
            gst_video::VideoFormat::I420,
            gst_video::VideoFormat::Nv12,
            gst_video::VideoFormat::Bgrx,
        ];
        let dims = [4, 8, 3];

        for format in formats {
            let caps = gst::Caps::builder("video/x-raw")
                .field("format", format.to_str())
                .build();
            let structure = caps.structure(0).unwrap();

            let error = VideoTensorLayout::from_caps(&dims, structure).unwrap_err();
            assert_ne!(error.as_ptr(), std::ptr::null_mut());
            assert_eq!(
                error.code(),
                crate::VideoError::UnsupportedFormat.into_glib()
            );
        }
    }

    #[test]
    fn layout_from_caps_rejects_channel_mismatch() {
        gst::init().unwrap();

        let dims = [4, 8, 1];
        let caps = gst::Caps::builder("video/x-raw")
            .field("format", "RGB")
            .build();
        let structure = caps.structure(0).unwrap();

        let error = VideoTensorLayout::from_caps(&dims, structure).unwrap_err();
        assert_ne!(error.as_ptr(), std::ptr::null_mut());
        assert_eq!(error.domain(), *VIDEO_ERROR_QUARK);
        assert_eq!(error.code(), crate::VideoError::CapsMismatch.into_glib());
    }

    #[test]
    fn format_guess_f32_base_format_is_identity() {
        gst::init().unwrap();

        let format = video_format_guess(
            gst_video::VideoFormat::RgbF32le,
            crate::TensorDataType::Float32,
        )
        .unwrap();
        assert_eq!(format, gst_video::VideoFormat::RgbF32le);
    }

    #[test]
    fn format_guess_rejects_unsupported_combination() {
        gst::init().unwrap();

        let error = video_format_guess(gst_video::VideoFormat::Rgb, crate::TensorDataType::Int32)
            .unwrap_err();
        assert_ne!(error.as_ptr(), std::ptr::null_mut());
        assert_eq!(error.domain(), *VIDEO_ERROR_QUARK);
        assert_eq!(
            error.code(),
            crate::VideoError::UnsupportedFormat.into_glib()
        );
    }

    #[test]
    fn scales_offsets_identity_true_for_exact_identity() {
        gst::init().unwrap();

        let scales = [1.0, 1.0, 1.0];
        let offsets = [0.0, 0.0, 0.0];

        let identity =
            video_scales_offsets_are_identity(&scales, &offsets, crate::TensorDataType::Float32);
        assert!(identity);
    }

    #[test]
    fn scales_offsets_identity_false_on_nonzero_offset() {
        gst::init().unwrap();

        let scales = [1.0];
        let offsets = [0.5];

        let identity =
            video_scales_offsets_are_identity(&scales, &offsets, crate::TensorDataType::Float32);
        assert!(!identity);
    }
}
