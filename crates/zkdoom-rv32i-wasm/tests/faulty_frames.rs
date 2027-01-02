use std::fs;
use std::path::PathBuf;

use zkdoom_rv32i_wasm::{
    flip_proof_field_bit, swap_payload_proof, LigeritoVmLogicProver, LigeritoVmLogicVerifier,
};

fn load_guest(name: &str) -> Vec<u8> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/roms")
        .join(name);
    fs::read(&p).unwrap_or_else(|e| panic!("failed to read {}: {e}", p.display()))
}

#[test]
fn honest_doom_frames_verify_both_guests() {
    for guest in ["doom_logic_fast_rv32i.elf", "doom_logic_rv32i.elf"] {
        let elf = load_guest(guest);
        for experimental in [false, true] {
            let mut prover = LigeritoVmLogicProver::new_inner(&elf).expect("prover init");
            let verifier = LigeritoVmLogicVerifier::new(&elf).expect("verifier init");
            let (stats, payload) = prover
                .step_and_prove_only_batch_inner(1, 4, experimental, 1)
                .expect("honest prove");
            let v = verifier.verify_payload(&payload).expect("honest verify");
            assert!(v.ok, "{guest} exp={experimental} honest proof failed verify");
            assert_eq!(v.state_hash, stats.state_hash);
            println!(
                "HONEST OK {guest} exp={experimental}: {}f cyc={}/{} bytes={} prove={:.1}ms ver={:.1}ms hash=0x{:08x}",
                stats.tics_proved,
                stats.cycles,
                stats.num_cycles_padded,
                stats.proof_bytes,
                stats.prove_ms,
                v.verify_ms,
                v.state_hash
            );
        }
    }
}

#[test]
fn verifier_rejects_all_faulty_frame_attacks() {
    for guest in ["doom_logic_fast_rv32i.elf", "doom_logic_rv32i.elf"] {
        let elf = load_guest(guest);
        let mut prover = LigeritoVmLogicProver::new_inner(&elf).expect("prover init");
        let verifier = LigeritoVmLogicVerifier::new(&elf).expect("verifier init");
        let (_stats, payload) = prover
            .step_and_prove_only_batch_inner(3, 4, false, 1)
            .expect("honest prove");
        let report = verifier
            .run_faulty_frame_audit(&payload)
            .expect("audit runs");
        println!("AUDIT {guest}: {report}");
        assert!(report.contains(r#""honest_ok":true"#), "{guest}: {report}");
        assert!(report.contains(r#""rejected":6,"total":6"#), "{guest}: {report}");
    }
}

#[test]
fn verifier_rejects_single_bit_flips_across_proof() {
    let elf = load_guest("doom_logic_fast_rv32i.elf");
    let mut prover = LigeritoVmLogicProver::new_inner(&elf).expect("prover init");
    let verifier = LigeritoVmLogicVerifier::new(&elf).expect("verifier init");
    let (_stats, payload) = prover
        .step_and_prove_only_batch_inner(1, 4, false, 1)
        .expect("honest prove");
    assert!(verifier.verify_payload(&payload).expect("honest").ok);

    for slot in 0..8 {
        let bad = flip_proof_field_bit(&payload, slot).expect("flip bit");
        let err = verifier
            .verify_payload(&bad)
            .expect_err(&format!("slot {slot} bit-flip was UNEXPECTEDLY ACCEPTED"));
        assert!(
            err.starts_with("verify_vm_bitz:"),
            "slot {slot} rejected for wrong reason: {err}"
        );
        println!("BIT-FLIP REJECTED slot={slot}: {err}");
    }
}

#[test]
fn verifier_rejects_replayed_frame_proof() {
    let elf = load_guest("doom_logic_fast_rv32i.elf");
    let mut p_a = LigeritoVmLogicProver::new_inner(&elf).expect("prover A init");
    let mut p_b = LigeritoVmLogicProver::new_inner(&elf).expect("prover B init");
    let verifier = LigeritoVmLogicVerifier::new(&elf).expect("verifier init");
    let (s1, pl1) = p_a
        .step_and_prove_only_batch_inner(1, 4, false, 1)
        .expect("batch A prove");
    let (s2, pl2) = p_b
        .step_and_prove_only_batch_inner(2, 4, false, 1)
        .expect("batch B prove");
    assert_eq!(
        s1.num_cycles_padded, s2.num_cycles_padded,
        "batches should share padded cycle count to force cryptographic rejection"
    );
    assert_ne!(s1.state_hash, s2.state_hash, "batches must differ");

    let replay_1_on_2 = swap_payload_proof(&pl2, &pl1).expect("swap 1->2");
    let e1 = verifier
        .verify_payload(&replay_1_on_2)
        .expect_err("replay 1->2 UNEXPECTEDLY ACCEPTED");
    assert!(
        e1.starts_with("verify_vm_bitz: proof rejected"),
        "unexpected err: {e1}"
    );

    let replay_2_on_1 = swap_payload_proof(&pl1, &pl2).expect("swap 2->1");
    let e2 = verifier
        .verify_payload(&replay_2_on_1)
        .expect_err("replay 2->1 UNEXPECTEDLY ACCEPTED");
    assert!(
        e2.starts_with("verify_vm_bitz: proof rejected"),
        "unexpected err: {e2}"
    );
    println!("CRYPTO REPLAY REJECTED 1->2 ({e1}) | 2->1 ({e2})");
}

#[test]
fn verifier_rejects_wrong_guest_binary() {
    let fast_elf = load_guest("doom_logic_fast_rv32i.elf");
    let std_elf = load_guest("doom_logic_rv32i.elf");
    let mut prover = LigeritoVmLogicProver::new_inner(&fast_elf).expect("fast prover init");
    let wrong_verifier = LigeritoVmLogicVerifier::new(&std_elf).expect("std verifier init");
    let (_stats, payload) = prover
        .step_and_prove_only_batch_inner(1, 4, false, 1)
        .expect("fast prove");
    let err = wrong_verifier
        .verify_payload(&payload)
        .expect_err("wrong guest proof UNEXPECTEDLY ACCEPTED");
    assert!(
        err.starts_with("verify_vm_bitz:"),
        "wrong guest rejected for wrong reason: {err}"
    );
    println!("WRONG GUEST REJECTED: {err}");
}

#[test]
fn prover_refuses_to_prove_faulty_frames() {
    let elf = load_guest("doom_logic_fast_rv32i.elf");
    let prover = LigeritoVmLogicProver::new_inner(&elf).expect("prover init");
    for attack in ["forged_state_hash", "forged_ammo_ram", "forged_gas"] {
        let err = prover
            .try_prove_forged_frame(1, 4, attack)
            .expect_err(&format!("prover UNEXPECTEDLY proved forged frame: {attack}"));
        println!("PROVER REFUSED {attack}: {err}");
    }
}

#[cfg(feature = "webgpu-native")]
#[test]
fn webgpu_prover_rejects_faulty_frames() {
    let elf = load_guest("doom_logic_fast_rv32i.elf");
    let mut prover = LigeritoVmLogicProver::new_inner(&elf).expect("prover init");
    prover.set_fast_gpu_gkr(true);
    let verifier = LigeritoVmLogicVerifier::new(&elf).expect("verifier init");
    let (_stats, payload) = prover
        .step_and_prove_only_batch_webgpu_native(1, 4, false, 1)
        .expect("webgpu prove");
    let report = verifier
        .run_faulty_frame_audit(&payload)
        .expect("webgpu audit runs");
    println!("WEBGPU AUDIT: {report}");
    assert!(report.contains(r#""honest_ok":true"#), "{report}");
    assert!(report.contains(r#""rejected":6,"total":6"#), "{report}");
}

#[test]
fn gui_validity_lab_methods_cover_all_20_checks() {
    let fast_elf = load_guest("doom_logic_fast_rv32i.elf");
    let std_elf = load_guest("doom_logic_rv32i.elf");
    let mut prover_a = LigeritoVmLogicProver::new_inner(&fast_elf).expect("prover A init");
    let mut prover_b = LigeritoVmLogicProver::new_inner(&fast_elf).expect("prover B init");
    let verifier = LigeritoVmLogicVerifier::new(&fast_elf).expect("verifier init");

    let (sa, pa) = prover_a
        .step_and_prove_only_batch_inner(1, 4, false, 1)
        .expect("batch A");
    let (_sb, pb) = prover_b
        .step_and_prove_only_batch_inner(2, 4, false, 1)
        .expect("batch B");

    let tamper = verifier.run_faulty_frame_audit(&pa).expect("tamper audit");
    assert!(tamper.contains(r#""honest_ok":true"#), "{tamper}");
    assert!(tamper.contains(r#""rejected":6,"total":6"#), "{tamper}");

    let bitflip = verifier.run_bitflip_audit(&pa).expect("bitflip audit");
    assert!(bitflip.contains(r#""honest_ok":true"#), "{bitflip}");
    assert!(bitflip.contains(r#""rejected":8,"total":8"#), "{bitflip}");

    let replay = verifier.run_replay_audit(&pa, &pb).expect("replay audit");
    assert!(replay.contains(r#""honest_ok":true"#), "{replay}");
    assert!(replay.contains(r#""rejected":2,"total":2"#), "{replay}");

    let wrong = verifier
        .run_wrong_guest_audit(&pa, &std_elf)
        .expect("wrong guest audit");
    assert!(wrong.contains(r#""honest_ok":true"#), "{wrong}");
    assert!(wrong.contains(r#""rejected":1,"total":1"#), "{wrong}");

    let forge = verifier
        .run_forged_prove_audit(&fast_elf)
        .expect("forged prove audit");
    assert!(forge.contains(r#""honest_ok":true"#), "{forge}");
    assert!(forge.contains(r#""rejected":3,"total":3"#), "{forge}");

    let info = verifier.inspect_payload(&pa).expect("inspect payload");
    assert!(
        info.contains(&format!(r#""state_hash":{}"#, sa.state_hash)),
        "{info}"
    );
    let cm1_start = info.find(r#""cm1_root_hex":""#).expect("cm1 key") + 16;
    let cm1_end = info[cm1_start..].find('"').expect("cm1 end") + cm1_start;
    assert_eq!(cm1_end - cm1_start, 64, "cm1_root_hex length: {info}");
    let cm2_start = info.find(r#""cm2_root_hex":""#).expect("cm2 key") + 16;
    let cm2_end = info[cm2_start..].find('"').expect("cm2 end") + cm2_start;
    assert_eq!(cm2_end - cm2_start, 64, "cm2_root_hex length: {info}");
    println!("VALIDITY LAB 20/20 OK | inspect={info}");
}
