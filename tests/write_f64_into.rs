use byteorder::{BigEndian, ByteOrder, LittleEndian};

#[test]
fn f64_slices_preserve_bits_without_integer_alignment() {
    #[derive(Clone, Copy)]
    #[repr(C)]
    struct Frame {
        prefix: u32,
        values: [f64; 2],
    }

    // On AIX, f64 has alignment 4 while u64 has alignment 8. These adjacent
    // frames have size 20, so one values field is not aligned for u64.
    let frames = Box::new(
        [Frame {
            prefix: 7,
            values: [-0.0, f64::from_bits(0x7ff8_1234_5678_9abc)],
        }; 2],
    );
    #[cfg(target_os = "aix")]
    assert!(frames.iter().any(|f| {
        f.values.as_ptr() as usize % std::mem::align_of::<u64>() != 0
    }));

    for frame in frames.iter() {
        for len in 0..=frame.values.len() {
            let values = &frame.values[..len];
            let mut big = vec![0; len * 8];
            let mut little = vec![0; len * 8];
            BigEndian::write_f64_into(values, &mut big);
            LittleEndian::write_f64_into(values, &mut little);
            for (i, n) in values.iter().enumerate() {
                assert_eq!(&big[i * 8..(i + 1) * 8], &n.to_be_bytes());
                assert_eq!(&little[i * 8..(i + 1) * 8], &n.to_le_bytes());
            }
        }
    }
}

#[test]
#[should_panic]
fn f64_slice_rejects_short_destination() {
    BigEndian::write_f64_into(&[1.0, 2.0], &mut [0; 15]);
}

#[test]
#[should_panic]
fn f64_slice_rejects_long_destination() {
    LittleEndian::write_f64_into(&[1.0, 2.0], &mut [0; 17]);
}
