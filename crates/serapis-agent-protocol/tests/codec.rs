use serapis_agent_protocol::{
    DecodeError, EncodeError, Frame, Kind, MAX_FRAME_BYTES, MAX_PAYLOAD_BYTES, decode, encode,
};

#[test]
fn every_kind_round_trips_with_its_payload() {
    for kind in [
        Kind::RpcRequest,
        Kind::RpcResponse,
        Kind::Event,
        Kind::Log,
        Kind::Heartbeat,
    ] {
        let frame = Frame::new(kind, b"{\"method\":\"getStatus\"}".to_vec());
        let bytes = encode(&frame).expect("muat");
        let (decoded, consumed) = decode(&bytes).expect("terurai");

        assert_eq!(decoded, frame);
        assert_eq!(consumed, bytes.len());
    }
}

#[test]
fn two_frames_in_one_read_are_split_correctly() {
    let first = Frame::new(Kind::RpcRequest, b"one".to_vec());
    let second = Frame::new(Kind::Event, b"boot_completed".to_vec());

    let mut stream = encode(&first).unwrap();
    stream.extend(encode(&second).unwrap());

    let (a, used) = decode(&stream).unwrap();
    let (b, used_rest) = decode(&stream[used..]).unwrap();

    assert_eq!(a, first);
    assert_eq!(b, second);
    assert_eq!(used + used_rest, stream.len());
}

#[test]
fn a_partial_header_is_incomplete_not_an_error() {
    let bytes = encode(&Frame::heartbeat()).unwrap();

    assert_eq!(decode(&bytes[..3]), Err(DecodeError::Incomplete));
}

#[test]
fn a_partial_payload_is_incomplete() {
    let bytes = encode(&Frame::new(Kind::Log, b"abcdef".to_vec())).unwrap();

    assert_eq!(decode(&bytes[..5]), Err(DecodeError::Incomplete));
}

#[test]
fn a_declared_length_beyond_the_cap_is_rejected_before_allocating() {
    let mut bytes = ((MAX_FRAME_BYTES + 1) as u32).to_le_bytes().to_vec();
    bytes.push(Kind::Log.to_u8());

    assert_eq!(
        decode(&bytes),
        Err(DecodeError::Oversized {
            declared: (MAX_FRAME_BYTES + 1) as u32
        })
    );
}

#[test]
fn a_zero_length_frame_is_rejected() {
    assert_eq!(decode(&[0, 0, 0, 0]), Err(DecodeError::Empty));
}

#[test]
fn an_unknown_kind_is_named_in_the_error() {
    let frame = vec![2, 0, 0, 0, 99, 0];

    assert_eq!(decode(&frame), Err(DecodeError::UnknownKind(99)));
}

#[test]
fn the_largest_legal_payload_is_accepted_and_one_byte_more_is_not() {
    let exact = Frame::new(Kind::RpcResponse, vec![0xAB; MAX_PAYLOAD_BYTES]);
    let bytes = encode(&exact).expect("payload maksimum harus muat");
    assert_eq!(bytes.len(), 4 + MAX_FRAME_BYTES);
    assert_eq!(decode(&bytes).unwrap().0, exact);

    let oversized = Frame::new(Kind::RpcResponse, vec![0xAB; MAX_PAYLOAD_BYTES + 1]);
    assert_eq!(
        encode(&oversized),
        Err(EncodeError::PayloadTooLarge(MAX_PAYLOAD_BYTES + 1))
    );
}

#[test]
fn a_deterministic_sweep_round_trips_every_length() {
    // Generator sederhana dan deterministik: tes ini harus memberi hasil yang sama di
    // mesin mana pun, tanpa dependensi.
    let mut state: u32 = 0x5eed_1234;
    for length in 0..=512usize {
        let payload: Vec<u8> = (0..length)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 24) as u8
            })
            .collect();

        let frame = Frame::new(Kind::RpcRequest, payload);
        let bytes = encode(&frame).unwrap();
        let (decoded, consumed) = decode(&bytes).unwrap();

        assert_eq!(decoded.kind, Kind::RpcRequest);
        assert_eq!(decoded.payload.len(), length);
        assert_eq!(consumed, bytes.len());
    }
}
