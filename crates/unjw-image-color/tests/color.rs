use unjw_image_color::{ColorPlan, LINEAR, Layout, SRGB, XYZ, cmyk_color, icc};

const HEAD: i32 = i32::from_be_bytes(*b"head");

#[test]
fn bundled_headers_follow_target_release() {
    for id in 1000..=1004 {
        for release in [21, 25] {
            let profile = icc::bundled(id, release, None).unwrap();
            assert_eq!(icc::identify(&profile), Some(id));
            let header = icc::bundled(id, release, Some(HEAD)).unwrap();
            assert_eq!(header.as_ref(), &profile[..128]);
            if release == 21 && matches!(id, 1000 | 1001 | 1003) {
                assert_eq!(&header[40..44], b"APPL");
            }
        }
    }
    assert!(icc::bundled(999, 25, None).is_none());
}

#[test]
fn editing_checks_intent_and_directory_bounds() {
    let mut profile = icc::bundled(SRGB, 25, None).unwrap().into_owned();
    let mut header = icc::tag(&profile, HEAD).unwrap().to_vec();
    header[67] = 3;
    let edited = icc::edit(&profile, HEAD, &header).unwrap();
    assert_eq!(edited[67], 3);
    assert_eq!(edited[128..], profile[128..]);
    header[67] = 4;
    assert!(icc::edit(&profile, HEAD, &header).is_none());
    profile[136..140].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(icc::identify(&profile).is_none());
    assert!(icc::edit(&profile, HEAD, &edited[..128]).is_none());
}

#[test]
fn embedded_linear_rgb_quantizes_to_srgb_bytes() {
    let profile = icc::bundled(LINEAR, 25, None).unwrap();
    let transform = icc::Transform::from_profile(&profile).unwrap().unwrap();
    let mut rgb = [0, 1, 2, 64, 128, 255];
    transform.apply(&mut rgb);
    assert_eq!(rgb, [0, 13, 22, 137, 188, 255]);
}

#[test]
fn plan_owns_profile_and_preserves_alpha() {
    assert!(Layout::new(&[8, 0, 8], 3, false).is_none());
    let layout = Layout::new(&[8; 4], 3, false).unwrap();
    let mut plan = ColorPlan::new(layout, layout);
    let mut profile = icc::bundled(LINEAR, 25, None).unwrap().into_owned();
    plan.push(LINEAR, Some(&profile)).unwrap();
    profile.fill(0);
    plan.push(SRGB, None).unwrap();
    assert_eq!(plan.pixel([0, 128, 255, 67]), Some([0, 188, 255, 67]));
}

// A zero-valued 2x2x2x2 lut8Type with only the forward direction.
fn cmyk_profile() -> Vec<u8> {
    let size = 48 + 4 * 256 + 16 * 3 + 3 * 256;
    let mut data = vec![0; 144 + size];
    data[..4].copy_from_slice(&((144 + size) as u32).to_be_bytes());
    data[16..24].copy_from_slice(b"CMYKXYZ ");
    data[36..40].copy_from_slice(b"acsp");
    data[131] = 1;
    data[132..136].copy_from_slice(b"A2B0");
    data[139] = 144;
    data[140..144].copy_from_slice(&(size as u32).to_be_bytes());
    data[144..148].copy_from_slice(b"mft1");
    data[152..155].copy_from_slice(&[4, 3, 2]);
    data
}

#[test]
fn cmyk_distinguishes_missing_direction_from_invalid_table() {
    let mut data = cmyk_profile();
    assert_eq!(cmyk_color(&data, XYZ, false, [0.5; 4]), Some(([0.; 4], 3)));
    assert_eq!(cmyk_color(&data, SRGB, true, [0.; 4]), Some(([0.; 4], 0)));
    data[154] = 1;
    assert_eq!(cmyk_color(&data, SRGB, false, [0.; 4]), None);
    assert_eq!(cmyk_color(&data[..128], SRGB, true, [0.; 4]), None);
}
