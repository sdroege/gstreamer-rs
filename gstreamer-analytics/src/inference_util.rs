// Take a look at the license at the top of the repository in the LICENSE file.

use crate::ffi;
use glib::translate::*;

#[doc(alias = "gst_analytics_inference_caps_has_tensor_group")]
pub fn inference_caps_has_tensor_group(
    caps: &gst::CapsRef,
    group_id: impl IntoOptionalGStr,
) -> bool {
    skip_assert_initialized!();

    unsafe {
        from_glib(group_id.run_with_gstr(|str| {
            ffi::gst_analytics_inference_caps_has_tensor_group(
                caps.as_ptr(),
                str.map_or(std::ptr::null(), |id| id.as_ptr()),
            )
        }))
    }
}

#[doc(alias = "gst_analytics_inference_transform_sink_caps")]
pub fn inference_transform_sink_caps(
    caps: &gst::CapsRef,
    restrictions: &gst::CapsRef,
    model_tensorgroups: Option<&gst::StructureRef>,
    group_id: impl IntoOptionalGStr,
) -> gst::Caps {
    skip_assert_initialized!();

    unsafe {
        let ptr = group_id.run_with_gstr(|str| {
            ffi::gst_analytics_inference_transform_sink_caps(
                caps.as_mut_ptr(),
                restrictions.as_mut_ptr(),
                model_tensorgroups.map_or(std::ptr::null(), |s| s.as_ptr()),
                str.map_or(std::ptr::null(), |id| id.as_ptr()),
            )
        });
        gst::Caps::from_glib_full(ptr)
    }
}

#[doc(alias = "gst_analytics_inference_transform_src_caps")]
pub fn inference_transform_src_caps(caps: &gst::CapsRef, restrictions: &gst::Caps) -> gst::Caps {
    skip_assert_initialized!();

    unsafe {
        gst::Caps::from_glib_full(ffi::gst_analytics_inference_transform_src_caps(
            caps.as_mut_ptr(),
            restrictions.as_mut_ptr(),
        ))
    }
}

mod tests {
    #![allow(unused)]
    use super::*;
    use std::str::FromStr;

    // Tests taken from monorepo:
    // gstreamer/subprojects/gst-plugins-bad/tests/check/libs/analyticsinferenceutils.c

    // A fictitious accelerator memory feature.
    const ACCEL_MEMORY_FEATURE: &str = "memory:TestAccel";

    #[test]
    fn sink_restricts_against_restrictions() {
        gst::init().unwrap();

        let mut restrictions = gst::Caps::builder("video/x-raw")
            .field("width", gst::IntRange::new(1, 1920))
            .build();
        let caps = gst::Caps::builder("video/x-raw")
            .field("width", gst::IntRange::new(1, 4096))
            .build();
        let result = inference_transform_sink_caps(&caps, &restrictions, None, None::<&str>);

        assert_eq!(result.size(), 1);

        let width: gst::IntRange<i32> = result.structure(0).unwrap().get("width").unwrap();
        assert_eq!(width.min(), 1);
        assert_eq!(width.max(), 1920);
    }

    #[test]
    fn sink_drops_structure_on_own_group_upstream() {
        gst::init().unwrap();

        let mut restrictions = gst::Caps::builder("video/x-raw")
            .field("width", gst::IntRange::new(1, 1920))
            .build();
        let model_groups = gst::Structure::builder("tensorgroups")
            .field("yolo", 1i32)
            .build();
        let mut caps = gst::Caps::builder("video/x-raw")
            .field("width", gst::IntRange::new(1, 4096))
            .build();
        {
            let caps = caps.make_mut();
            let s0 = caps.structure_mut(0).unwrap();
            s0.set(
                "tensors",
                gst::Structure::builder("tensorgroups")
                    .field("yolo", 99i32)
                    .build(),
            );
        }
        let result = inference_transform_sink_caps(
            &caps,
            &restrictions,
            Some(model_groups.as_ref()),
            Some("yolo"),
        );

        assert!(result.is_empty());
    }

    #[test]
    fn sink_any_caps_uses_restrictions() {
        gst::init().unwrap();

        let mut restrictions = gst::Caps::from_str(
            format!(
                "video/x-raw, width=(int)[1,1920]; video/x-raw({ACCEL_MEMORY_FEATURE}), width=(int)[1,1920]",
            )
            .as_str(),
        ).unwrap();

        let model_groups = gst::Structure::builder("tensorgroups")
            .field("yolo", 1i32)
            .build();

        let mut caps = gst::Caps::new_any();

        let mut result =
            inference_transform_sink_caps(&caps, &restrictions, Some(&model_groups), Some("yolo"));

        assert_eq!(result.size(), 2);

        let result = result.make_mut();
        for s in result.iter_mut() {
            let tensors_value = s.get::<gst::Structure>("tensors").unwrap();
            assert!(tensors_value.has_field("yolo"));
            s.remove_field("tensors");
        }

        assert_eq!(result, restrictions.as_ref());

        let mut caps_clone = caps.clone();
        let result =
            inference_transform_sink_caps(&caps, &caps_clone, Some(&model_groups), Some("yolo"));
        assert!(caps.is_any());
    }

    #[test]
    fn src_restricts_against_restrictions() {
        gst::init().unwrap();

        let restrictions = gst::Caps::builder("video/x-raw")
            .field("width", gst::IntRange::new(1, 1920))
            .build();
        let caps = gst::Caps::builder("video/x-raw")
            .field("width", gst::IntRange::new(1, 4096))
            .build();
        let result = inference_transform_src_caps(&caps, &restrictions);

        assert_eq!(result.size(), 1);

        let width: gst::IntRange<i32> = result.structure(0).unwrap().get("width").unwrap();

        assert_eq!(width.min(), 1);
        assert_eq!(width.max(), 1920);
    }

    #[test]
    fn src_any_caps_returns_restrictions() {
        gst::init().unwrap();

        let restrictions = gst::Caps::from_str(format!(
            "video/x-raw, width=(int)[1,1920]; video/x-raw({ACCEL_MEMORY_FEATURE}), width=(int)[1,1920]"
        ).as_str()).unwrap();
        let caps = gst::Caps::new_any();
        let result = inference_transform_src_caps(&caps, &restrictions);

        assert_eq!(result, restrictions);
        assert_eq!(result.as_ptr(), restrictions.as_ptr());
    }

    #[test]
    fn caps_has_tensor_group_true_when_present() {
        gst::init().unwrap();

        let groups = gst::Structure::builder("tensorgroups")
            .field("yolo", 1i32)
            .build();
        let mut caps = gst::Caps::builder("video/x-raw").build();
        let caps = caps.make_mut();
        let s0 = caps.structure_mut(0).unwrap();
        s0.set("tensors", &groups);
        drop(groups);

        assert!(inference_caps_has_tensor_group(caps, Some("yolo")));
        assert!(!inference_caps_has_tensor_group(caps, Some("ssd")));
        assert!(!inference_caps_has_tensor_group(caps, None::<&str>));
    }

    #[test]
    fn caps_has_tensor_group_false_without_tensors_field() {
        gst::init().unwrap();

        let caps = gst::Caps::builder("video/x-raw").build();
        assert!(!inference_caps_has_tensor_group(&caps, Some("yolo")));
    }
}
