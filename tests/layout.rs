use libpfctl_sys as sys;
use std::mem::{align_of, offset_of, size_of};

#[test]
fn core_structures_have_c_compatible_layout_invariants() {
    assert_eq!(align_of::<sys::pfctl_handle>(), 1);
    assert!(size_of::<sys::pfctl_rule>() >= 1024);
    assert!(size_of::<sys::pfctl_eth_rule>() >= 256);
    assert_eq!(offset_of!(sys::pfioc_trans, size), 0);
    assert_eq!(offset_of!(sys::pfioc_trans, esize), 4);
    assert_eq!(size_of::<sys::pfioc_trans_pfioc_trans_e>(), 1032);
    assert_eq!(offset_of!(sys::pfioc_trans_pfioc_trans_e, anchor), 4);
    assert_eq!(offset_of!(sys::pfioc_trans_pfioc_trans_e, ticket), 1028);
    assert!(matches!(offset_of!(sys::pfr_addr, pfra_af), 16 | 32));
    assert_eq!(sys::PF_TABLE_NAME_SIZE, 32);
    assert_eq!(sys::MAXPATHLEN, 1024);
    assert_eq!(sys::IFNAMSIZ, 16);
}

#[test]
fn ioctl_values_match_freebsd_abi() {
    assert_eq!(sys::LIBPFCTL_DIOCXBEGIN, 3_222_291_537);
    assert_eq!(sys::LIBPFCTL_DIOCXCOMMIT, 3_222_291_538);
    assert_eq!(sys::LIBPFCTL_DIOCXROLLBACK, 3_222_291_539);
    assert_eq!(sys::PF_RULESET_NAT, sys::PF_RULESET_FILTER + 1);
    assert_eq!(sys::PF_RULESET_MAX + 2, 7);
}
