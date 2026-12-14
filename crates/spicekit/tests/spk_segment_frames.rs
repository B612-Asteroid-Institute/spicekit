use std::fs::OpenOptions;
use std::io::{Seek, SeekFrom, Write};

use spicekit::{KernelPool, NaifFrame, PoolError, SpkError, SpkFile, SpkWriter, Type9Segment};
use tempfile::NamedTempFile;

const J2000: i32 = 1;
const ECLIPJ2000: i32 = 17;
const UNSUPPORTED_FRAME: i32 = 999;
const TYPE_9: i32 = 9;
const TYPE_13: i32 = 13;

// This is deliberately derived independently of spicekit's rotation helper:
// the IAU J2000 mean obliquity is 84381.448 arcseconds.
fn rotate_j2000_to_eclipj2000(state: [f64; 6]) -> [f64; 6] {
    let epsilon = (84_381.448_f64 / 3_600.0).to_radians();
    let (s, c) = epsilon.sin_cos();
    [
        state[0],
        c * state[1] + s * state[2],
        -s * state[1] + c * state[2],
        state[3],
        c * state[4] + s * state[5],
        -s * state[4] + c * state[5],
    ]
}

fn linear_state(base: [f64; 3], velocity: [f64; 3], et: f64) -> [f64; 6] {
    [
        base[0] + velocity[0] * et,
        base[1] + velocity[1] * et,
        base[2] + velocity[2] * et,
        velocity[0],
        velocity[1],
        velocity[2],
    ]
}

fn native_state(frame_id: i32, j2000: [f64; 6]) -> [f64; 6] {
    match frame_id {
        J2000 | UNSUPPORTED_FRAME => j2000,
        ECLIPJ2000 => rotate_j2000_to_eclipj2000(j2000),
        _ => panic!("test helper does not know frame {frame_id}"),
    }
}

#[derive(Clone, Copy)]
struct DiscreteSegment {
    target: i32,
    center: i32,
    frame_id: i32,
    base_j2000: [f64; 3],
    velocity_j2000: [f64; 3],
}

fn write_discrete_segments(segments: &[DiscreteSegment], data_type: i32) -> NamedTempFile {
    let mut writer = SpkWriter::new_spk("frame-regression");
    for segment in segments {
        let epochs = vec![0.0, 10.0];
        let states = epochs
            .iter()
            .flat_map(|&et| {
                native_state(
                    segment.frame_id,
                    linear_state(segment.base_j2000, segment.velocity_j2000, et),
                )
            })
            .collect();
        writer
            .add_type9(Type9Segment {
                target: segment.target,
                center: segment.center,
                frame_id: segment.frame_id,
                start_et: epochs[0],
                end_et: *epochs.last().unwrap(),
                segment_id: format!("FRAME_{}_{}_{}", segment.target, segment.center, data_type),
                degree: 1,
                states,
                epochs,
            })
            .unwrap();
    }
    let file = NamedTempFile::new().unwrap();
    writer.write(file.path()).unwrap();

    if data_type == TYPE_13 {
        // The discrete Type 9 and Type 13 layouts both store six-component
        // states, epochs, and a trailing window-size-minus-one value. Change
        // only each DAF summary's data-type integer so the same independently
        // constructed linear state exercises the Type 13 Hermite reader.
        // Record 2 starts at byte 1024; its 24-byte header is followed by
        // 40-byte summaries. Within each summary the type follows two f64
        // bounds, target, center, and frame.
        const SUMMARY_RECORD_OFFSET: u64 = 1024;
        const SUMMARY_HEADER_BYTES: u64 = 24;
        const SUMMARY_BYTES: u64 = 40;
        const DATA_TYPE_OFFSET: u64 = 16 + 12;
        let mut path = OpenOptions::new().write(true).open(file.path()).unwrap();
        for index in 0..segments.len() as u64 {
            let offset = SUMMARY_RECORD_OFFSET
                + SUMMARY_HEADER_BYTES
                + index * SUMMARY_BYTES
                + DATA_TYPE_OFFSET;
            path.seek(SeekFrom::Start(offset)).unwrap();
            path.write_all(&TYPE_13.to_le_bytes()).unwrap();
        }
        path.sync_all().unwrap();
    } else {
        assert_eq!(data_type, TYPE_9);
    }
    file
}

fn write_discrete_spk(
    target: i32,
    center: i32,
    frame_id: i32,
    data_type: i32,
    base_j2000: [f64; 3],
    velocity_j2000: [f64; 3],
) -> NamedTempFile {
    write_discrete_segments(
        &[DiscreteSegment {
            target,
            center,
            frame_id,
            base_j2000,
            velocity_j2000,
        }],
        data_type,
    )
}

fn assert_state_close(actual: [f64; 6], expected: [f64; 6]) {
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        let tolerance = 2.0e-11 * expected.abs().max(1.0);
        assert!(
            (actual - expected).abs() <= tolerance,
            "component {index}: actual {actual:.17e}, expected {expected:.17e}, tolerance {tolerance:.3e}"
        );
    }
}

fn negate(mut state: [f64; 6]) -> [f64; 6] {
    for value in &mut state {
        *value = -*value;
    }
    state
}

#[test]
fn type9_and_type13_direct_states_honor_declared_frames() {
    let base = [12_345.25, -23_456.5, 34_567.75];
    let velocity = [1.25, -2.5, 3.75];

    for data_type in [TYPE_9, TYPE_13] {
        for frame_id in [J2000, ECLIPJ2000] {
            let file = write_discrete_spk(1_001, 0, frame_id, data_type, base, velocity);
            let spk = SpkFile::open(file.path()).unwrap();
            assert_eq!(spk.segments()[0].data_type, data_type);
            assert_eq!(spk.segments()[0].frame, frame_id);

            for et in [0.0, 4.25, 10.0] {
                let expected_j2000 = linear_state(base, velocity, et);
                let expected_eclip = rotate_j2000_to_eclipj2000(expected_j2000);
                assert_state_close(spk.state(1_001, 0, et).unwrap(), expected_j2000);
                assert_state_close(
                    spk.state_in_frame(1_001, 0, et, NaifFrame::J2000).unwrap(),
                    expected_j2000,
                );
                assert_state_close(
                    spk.state_in_frame(1_001, 0, et, NaifFrame::EclipJ2000)
                        .unwrap(),
                    expected_eclip,
                );
                assert_state_close(spk.state(0, 1_001, et).unwrap(), negate(expected_j2000));
            }

            // Exercise the direct-segment MRU fast path after endpoint and
            // reverse reads; the answer must be independent of query history.
            let first = spk.state(1_001, 0, 4.25).unwrap();
            let second = spk.state(1_001, 0, 4.25).unwrap();
            assert_eq!(first.map(f64::to_bits), second.map(f64::to_bits));
        }
    }
}

#[test]
fn mixed_frame_edges_are_normalized_before_single_file_chain_arithmetic() {
    let spacecraft_base = [7_000.0, -8_000.0, 9_000.0];
    let spacecraft_velocity = [0.75, -1.25, 1.5];
    let center_base = [101_000.0, 202_000.0, -303_000.0];
    let center_velocity = [-4.0, 5.0, -6.0];

    for data_type in [TYPE_9, TYPE_13] {
        let file = write_discrete_segments(
            &[
                DiscreteSegment {
                    target: 1_001,
                    center: 10,
                    frame_id: ECLIPJ2000,
                    base_j2000: spacecraft_base,
                    velocity_j2000: spacecraft_velocity,
                },
                DiscreteSegment {
                    target: 10,
                    center: 0,
                    frame_id: J2000,
                    base_j2000: center_base,
                    velocity_j2000: center_velocity,
                },
            ],
            data_type,
        );
        let spk = SpkFile::open(file.path()).unwrap();
        for et in [0.0, 3.5, 10.0] {
            let edge = linear_state(spacecraft_base, spacecraft_velocity, et);
            let center_from_ssb = linear_state(center_base, center_velocity, et);
            let expected_j2000 = std::array::from_fn(|i| edge[i] + center_from_ssb[i]);
            assert_state_close(spk.state(1_001, 0, et).unwrap(), expected_j2000);
            assert_state_close(
                spk.state_in_frame(1_001, 0, et, NaifFrame::EclipJ2000)
                    .unwrap(),
                rotate_j2000_to_eclipj2000(expected_j2000),
            );
            assert_state_close(spk.state(0, 1_001, et).unwrap(), negate(expected_j2000));
        }
    }
}

#[test]
fn mixed_frame_edges_are_normalized_before_multifile_chain_arithmetic() {
    let spacecraft_base = [7_000.0, -8_000.0, 9_000.0];
    let spacecraft_velocity = [0.75, -1.25, 1.5];
    let center_base = [101_000.0, 202_000.0, -303_000.0];
    let center_velocity = [-4.0, 5.0, -6.0];

    for data_type in [TYPE_9, TYPE_13] {
        let spacecraft = write_discrete_spk(
            1_001,
            10,
            ECLIPJ2000,
            data_type,
            spacecraft_base,
            spacecraft_velocity,
        );
        let center = write_discrete_spk(10, 0, J2000, data_type, center_base, center_velocity);
        let mut pool = KernelPool::new();
        pool.furnish(spacecraft.path()).unwrap();
        pool.furnish(center.path()).unwrap();

        for et in [0.0, 3.5, 10.0] {
            let edge = linear_state(spacecraft_base, spacecraft_velocity, et);
            let center_from_ssb = linear_state(center_base, center_velocity, et);
            let expected_j2000 = std::array::from_fn(|i| edge[i] + center_from_ssb[i]);
            let expected_eclip = rotate_j2000_to_eclipj2000(expected_j2000);

            assert_state_close(pool.spk_state(1_001, 0, et).unwrap(), expected_j2000);
            assert_state_close(
                pool.spk_state(0, 1_001, et).unwrap(),
                negate(expected_j2000),
            );
            assert_state_close(
                pool.spk_state_batch(1_001, 0, NaifFrame::J2000, &[et])
                    .unwrap()[0],
                expected_j2000,
            );
            assert_state_close(
                pool.spk_state_batch(1_001, 0, NaifFrame::EclipJ2000, &[et])
                    .unwrap()[0],
                expected_eclip,
            );
        }
    }
}

#[test]
fn spkfile_chain_skips_earlier_unsupported_edge_for_preferred_ssb_edge() {
    let target_ssb_base = [40_000.0, -50_000.0, 60_000.0];
    let target_ssb_velocity = [4.0, -5.0, 6.0];
    let observer_ssb_base = [7_000.0, 8_000.0, -9_000.0];
    let observer_ssb_velocity = [-0.7, 0.8, -0.9];

    for data_type in [TYPE_9, TYPE_13] {
        let file = write_discrete_segments(
            &[
                // This covering edge is encountered first but discarded by
                // SpkFile's existing preference for a covering SSB edge.
                DiscreteSegment {
                    target: 1_001,
                    center: 399,
                    frame_id: UNSUPPORTED_FRAME,
                    base_j2000: [1.0, 2.0, 3.0],
                    velocity_j2000: [0.1, 0.2, 0.3],
                },
                DiscreteSegment {
                    target: 1_001,
                    center: 0,
                    frame_id: J2000,
                    base_j2000: target_ssb_base,
                    velocity_j2000: target_ssb_velocity,
                },
                DiscreteSegment {
                    target: 10,
                    center: 0,
                    frame_id: J2000,
                    base_j2000: observer_ssb_base,
                    velocity_j2000: observer_ssb_velocity,
                },
            ],
            data_type,
        );
        let spk = SpkFile::open(file.path()).unwrap();
        for et in [0.0, 4.0, 10.0] {
            let target_ssb = linear_state(target_ssb_base, target_ssb_velocity, et);
            let observer_ssb = linear_state(observer_ssb_base, observer_ssb_velocity, et);
            let expected = std::array::from_fn(|i| target_ssb[i] - observer_ssb[i]);
            assert_state_close(spk.state(1_001, 10, et).unwrap(), expected);
        }
    }
}

#[test]
fn spkfile_chain_skips_later_unsupported_edge_after_first_non_ssb_choice() {
    let target_from_earth_base = [4_000.0, -5_000.0, 6_000.0];
    let target_from_earth_velocity = [0.4, -0.5, 0.6];
    let earth_ssb_base = [70_000.0, 80_000.0, -90_000.0];
    let earth_ssb_velocity = [-7.0, 8.0, -9.0];

    for data_type in [TYPE_9, TYPE_13] {
        let file = write_discrete_segments(
            &[
                // SpkFile's pre-existing fallback is the first covering
                // non-SSB edge; the later edge must not be evaluated.
                DiscreteSegment {
                    target: 1_001,
                    center: 399,
                    frame_id: J2000,
                    base_j2000: target_from_earth_base,
                    velocity_j2000: target_from_earth_velocity,
                },
                DiscreteSegment {
                    target: 1_001,
                    center: 301,
                    frame_id: UNSUPPORTED_FRAME,
                    base_j2000: [11.0, 12.0, 13.0],
                    velocity_j2000: [1.1, 1.2, 1.3],
                },
                DiscreteSegment {
                    target: 399,
                    center: 0,
                    frame_id: J2000,
                    base_j2000: earth_ssb_base,
                    velocity_j2000: earth_ssb_velocity,
                },
            ],
            data_type,
        );
        let spk = SpkFile::open(file.path()).unwrap();
        for et in [0.0, 4.0, 10.0] {
            let target_from_earth =
                linear_state(target_from_earth_base, target_from_earth_velocity, et);
            let earth_ssb = linear_state(earth_ssb_base, earth_ssb_velocity, et);
            let expected = std::array::from_fn(|i| target_from_earth[i] + earth_ssb[i]);
            assert_state_close(spk.state(1_001, 0, et).unwrap(), expected);
        }
    }
}

#[test]
fn spkfile_chain_still_errors_when_the_chosen_edge_is_unsupported() {
    let file = write_discrete_segments(
        &[
            DiscreteSegment {
                target: 1_001,
                center: 399,
                frame_id: UNSUPPORTED_FRAME,
                base_j2000: [1.0, 2.0, 3.0],
                velocity_j2000: [0.1, 0.2, 0.3],
            },
            DiscreteSegment {
                target: 399,
                center: 0,
                frame_id: J2000,
                base_j2000: [10.0, 20.0, 30.0],
                velocity_j2000: [1.0, 2.0, 3.0],
            },
        ],
        TYPE_9,
    );
    let spk = SpkFile::open(file.path()).unwrap();
    assert!(matches!(
        spk.state(1_001, 0, 5.0),
        Err(SpkError::UnsupportedFrame(UNSUPPORTED_FRAME))
    ));
}

#[test]
fn unsupported_selected_frame_fails_without_falling_through_priority() {
    let valid = write_discrete_spk(1_001, 0, J2000, TYPE_9, [1.0, 2.0, 3.0], [0.1, 0.2, 0.3]);
    let unsupported = write_discrete_spk(
        1_001,
        0,
        UNSUPPORTED_FRAME,
        TYPE_9,
        [11.0, 12.0, 13.0],
        [1.1, 1.2, 1.3],
    );

    let single = SpkFile::open(unsupported.path()).unwrap();
    assert!(matches!(
        single.state(1_001, 0, 5.0),
        Err(SpkError::UnsupportedFrame(UNSUPPORTED_FRAME))
    ));

    let mut pool = KernelPool::new();
    pool.furnish(valid.path()).unwrap();
    pool.furnish(unsupported.path()).unwrap();
    assert!(matches!(
        pool.spk_state(1_001, 0, 5.0),
        Err(PoolError::Spk(SpkError::UnsupportedFrame(
            UNSUPPORTED_FRAME
        )))
    ));
    assert!(matches!(
        pool.spk_state_batch(1_001, 0, NaifFrame::EclipJ2000, &[5.0]),
        Err(PoolError::Spk(SpkError::UnsupportedFrame(
            UNSUPPORTED_FRAME
        )))
    ));
}
