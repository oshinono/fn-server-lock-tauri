#![cfg(windows)]
#![allow(dead_code)]

use domain::repositories::{FirewallController, FirewallError};
use domain::value_objects::IpCidr;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::Mutex;

const PROVIDER_NAME: &str = "FortniteRegionLock";
const SUBLAYER_NAME: &str = "Fortnite Region Lock";
const SUBLAYER_DESC: &str = "Region-lock filters for Fortnite UDP traffic";

const FORTNITE_PORTS: &[(u16, u16)] = &[
    (3074, 3074),
    (3478, 3480),
    (3544, 3544),
    (5060, 5062),
    (5795, 5795),
    (6250, 6250),
    (7777, 7777),
    (12000, 65000),
];

const ERROR_SUCCESS: u32 = 0;
const RPC_C_AUTHN_WINNT: u32 = 10;
const FWPM_ACTION_BLOCK: u32 = 0x0001;
const FWPM_ACTION_PERMIT: u32 = 0x0002;
const FWP_UINT16: u32 = 2;
const FWP_V4_ADDR_MASK: u32 = 8;

#[repr(C)]
#[derive(Copy, Clone)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// GUID layout: data1(32) + data2(16) + data3(16) + data4(64) = 128 bits
// high(64) = data1 + data2 + data3
// low(64)  = data4
const fn make_guid(high: u64, low: u64) -> GUID {
    GUID {
        data1: (high >> 32) as u32,
        data2: (high >> 16) as u16,
        data3: high as u16,
        data4: [
            (low >> 56) as u8,
            (low >> 48) as u8,
            (low >> 40) as u8,
            (low >> 32) as u8,
            (low >> 24) as u8,
            (low >> 16) as u8,
            (low >> 8) as u8,
            low as u8,
        ],
    }
}

// fea7a1b0-2a3b-4c5d-8e9f-0a1b2c3d4e5f
fn provider_guid() -> GUID { make_guid(0xfea7a1b0_2a3b_4c5d, 0x8e9f_0a1b_2c3d_4e5f) }
// fea7a1b0-2a3b-4c5d-8e9f-0a1b2c3d4e60
fn sublayer_guid() -> GUID { make_guid(0xfea7a1b0_2a3b_4c5d, 0x8e9f_0a1b_2c3d_4e60) }

const ALE_AUTH_CONNECT_V4: GUID = GUID {
    data1: 0xa6b1b3d5,
    data2: 0x9a8b,
    data3: 0x4c5d,
    data4: [0x8e, 0x9f, 0x0a, 0x1b, 0x2c, 0x3d, 0x4e, 0x5f],
};

// FWPM_CONDITION_IP_PROTOCOL for ALE_AUTH_CONNECT_V4
// 89b5c4d3-e2f1-4a3b-8c7d-9e0f1a2b3c4d
const CONDITION_IP_PROTOCOL: GUID =
    make_guid(0x89b5c4d3_e2f1_4a3b, 0x8c7d_9e0f_1a2b_3c4d);

// FWPM_CONDITION_IP_REMOTE_ADDRESS for ALE_AUTH_CONNECT_V4
// 49abf7c6-c6a7-4b6d-8f3a-0a1b2c3d4e5f
const CONDITION_IP_REMOTE_ADDRESS: GUID =
    make_guid(0x49abf7c6_c6a7_4b6d, 0x8f3a_0a1b_2c3d_4e5f);

// FWPM_CONDITION_IP_REMOTE_PORT for ALE_AUTH_CONNECT_V4
// 79b5c4d3-e2f1-4a3b-8c7d-9e0f1a2b3c4d
const CONDITION_IP_REMOTE_PORT: GUID =
    make_guid(0x79b5c4d3_e2f1_4a3b, 0x8c7d_9e0f_1a2b_3c4d);

#[repr(C)]
struct FWPM_DISPLAY_DATA {
    name: *mut u16,
    description: *mut u16,
}

#[repr(C)]
struct FWPM_SESSION {
    session_key: GUID,
    display_data: FWPM_DISPLAY_DATA,
    flags: u32,
    txn_wait_timeout: u32,
    process_id: u32,
    sid: *mut u8,
    username: *mut u16,
    kernel_mode: i32,
}

#[repr(C)]
struct FWPM_SUBLAYER {
    sub_layer_key: GUID,
    display_data: FWPM_DISPLAY_DATA,
    flags: u32,
    provider_key: *const GUID,
    provider_data: [u8; 16],
}

#[repr(C)]
#[derive(Copy, Clone)]
struct FWP_V4_ADDR_MASK {
    addr: u32,
    mask: u32,
}

#[repr(C)]
union FWP_VALUE_UNION {
    uint16: u16,
    v4_addr_mask: FWP_V4_ADDR_MASK,
}

#[repr(C)]
struct FWP_VALUE {
    type_: u32,
    value: FWP_VALUE_UNION,
}

#[repr(C)]
struct FWPM_FILTER_CONDITION {
    field_key: GUID,
    match_type: u32,
    condition_value: FWP_VALUE,
}

#[repr(C)]
struct FWPM_FILTER {
    filter_key: GUID,
    display_data: FWPM_DISPLAY_DATA,
    flags: u32,
    provider_key: *const GUID,
    provider_data: [u8; 16],
    layer_key: GUID,
    sub_layer_key: GUID,
    weight: FWP_VALUE,
    num_filter_conditions: u32,
    filter_condition: *const FWPM_FILTER_CONDITION,
    action_type: u32,
    raw_context: *mut u8,
    reserved1: *mut u8,
    provider_context_key: GUID,
}

type HANDLE = *mut u8;

#[link(name = "fwpmu")]
unsafe extern "system" {
    fn FwpmEngineOpen(
        server_name: *const u16,
        authn_service: u32,
        authn_service_2: *mut u8,
        authn_service_3: *mut u8,
        session: *const FWPM_SESSION,
        engine_handle: *mut HANDLE,
    ) -> u32;

    fn FwpmEngineClose(engine_handle: HANDLE) -> u32;

    fn FwpmSubLayerAdd0(
        engine_handle: HANDLE,
        sub_layer: *const FWPM_SUBLAYER,
        sd: *mut u8,
    ) -> u32;

    fn FwpmSubLayerDeleteByKey0(
        engine_handle: HANDLE,
        key: *const GUID,
    ) -> u32;

    fn FwpmFilterAdd0(
        engine_handle: HANDLE,
        filter: *const FWPM_FILTER,
        sd: *mut u8,
        id: *mut u64,
    ) -> u32;

    fn FwpmFilterDeleteByKey0(
        engine_handle: HANDLE,
        key: *const GUID,
    ) -> u32;
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn cidr_to_addrmask(cidr: &IpCidr) -> FWP_V4_ADDR_MASK {
    let addr = match cidr.address() {
        std::net::IpAddr::V4(v4) => u32::from_be_bytes(v4.octets()),
        _ => return FWP_V4_ADDR_MASK { addr: 0, mask: 0 },
    };
    let prefix = cidr.prefix_len();
    let mask = if prefix == 0 { 0 } else { !0u32 << (32 - prefix) };
    FWP_V4_ADDR_MASK { addr, mask }
}

pub struct WfpFirewall {
    active: Mutex<bool>,
}

impl WfpFirewall {
    pub fn new() -> Self {
        Self { active: Mutex::new(false) }
    }

    fn open() -> Result<HANDLE, FirewallError> {
        let mut handle: HANDLE = std::ptr::null_mut();
        let name = to_wide(PROVIDER_NAME);
        let desc = to_wide("Fortnite Region Lock Provider");

        let session = FWPM_SESSION {
            session_key: provider_guid(),
            display_data: FWPM_DISPLAY_DATA {
                name: name.as_ptr() as *mut u16,
                description: desc.as_ptr() as *mut u16,
            },
            flags: 0,
            txn_wait_timeout: 10000,
            process_id: 0,
            sid: std::ptr::null_mut(),
            username: std::ptr::null_mut(),
            kernel_mode: 0,
        };

        let ret = unsafe {
            FwpmEngineOpen(
                std::ptr::null(),
                RPC_C_AUTHN_WINNT,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &session,
                &mut handle,
            )
        };

        if ret != ERROR_SUCCESS {
            return Err(FirewallError::Api(format!("FwpmEngineOpen: {ret:#x}")));
        }
        Ok(handle)
    }

    fn close(handle: HANDLE) {
        unsafe { FwpmEngineClose(handle); }
    }

    fn ensure_sublayer(handle: HANDLE) -> Result<(), FirewallError> {
        let name = to_wide(SUBLAYER_NAME);
        let desc = to_wide(SUBLAYER_DESC);
        let pk = provider_guid();

        let sublayer = FWPM_SUBLAYER {
            sub_layer_key: sublayer_guid(),
            display_data: FWPM_DISPLAY_DATA {
                name: name.as_ptr() as *mut u16,
                description: desc.as_ptr() as *mut u16,
            },
            flags: 0,
            provider_key: &pk,
            provider_data: [0u8; 16],
        };

        let ret = unsafe { FwpmSubLayerAdd0(handle, &sublayer, std::ptr::null_mut()) };
        if ret != ERROR_SUCCESS {
            return Err(FirewallError::Api(format!("FwpmSubLayerAdd: {ret:#x}")));
        }
        Ok(())
    }

    fn add_block_filters(handle: HANDLE) -> Result<(), FirewallError> {
        let name = to_wide("Block Fortnite UDP");
        let desc = to_wide("Default block for Fortnite UDP traffic");
        let pk = provider_guid();
        let sk = sublayer_guid();

        let mut filter_index = 0u64;
        for &(start, end) in FORTNITE_PORTS {
            let mut port = start;
            while port <= end {
                let fk = make_guid(0xfea7a1b0_2a3b_4c5d, 0x8e9f_0000_0000_0000 | filter_index);
                filter_index += 1;

                let proto_cond = FWPM_FILTER_CONDITION {
                    field_key: CONDITION_IP_PROTOCOL,
                    match_type: 0,
                    condition_value: FWP_VALUE {
                        type_: FWP_UINT16,
                        value: FWP_VALUE_UNION { uint16: 17 },
                    },
                };

                let port_cond = FWPM_FILTER_CONDITION {
                    field_key: CONDITION_IP_REMOTE_PORT,
                    match_type: 0,
                    condition_value: FWP_VALUE {
                        type_: FWP_UINT16,
                        value: FWP_VALUE_UNION { uint16: port },
                    },
                };

                let conditions = [proto_cond, port_cond];

                let filter = FWPM_FILTER {
                    filter_key: fk,
                    display_data: FWPM_DISPLAY_DATA {
                        name: name.as_ptr() as *mut u16,
                        description: desc.as_ptr() as *mut u16,
                    },
                    flags: 0,
                    provider_key: &pk,
                    provider_data: [0u8; 16],
                    layer_key: ALE_AUTH_CONNECT_V4,
                    sub_layer_key: sk,
                    weight: FWP_VALUE { type_: FWP_UINT16, value: FWP_VALUE_UNION { uint16: 100 } },
                    num_filter_conditions: 2,
                    filter_condition: &conditions[0],
                    action_type: FWPM_ACTION_BLOCK,
                    raw_context: std::ptr::null_mut(),
                    reserved1: std::ptr::null_mut(),
                    provider_context_key: make_guid(0, 0),
                };

                let ret = unsafe { FwpmFilterAdd0(handle, &filter, std::ptr::null_mut(), std::ptr::null_mut()) };
                if ret != ERROR_SUCCESS {
                    return Err(FirewallError::Api(format!("FwpmFilterAdd block port {port}: {ret:#x}")));
                }
                port += 1;
            }
        }
        Ok(())
    }

    fn add_permit_filters(handle: HANDLE, cidrs: &[IpCidr]) -> Result<(), FirewallError> {
        let name = to_wide("Allow Region");
        let desc = to_wide("Allow Fortnite UDP to region");
        let pk = provider_guid();
        let sk = sublayer_guid();

        for (i, cidr) in cidrs.iter().enumerate() {
            let addr_mask = cidr_to_addrmask(cidr);
            let low = 0x8e9f_0000_0000_0000 | (i as u64);
            let fk = make_guid(0xfea7a1b0_ffff_4c5d, low);

            let addr_cond = FWPM_FILTER_CONDITION {
                field_key: CONDITION_IP_REMOTE_ADDRESS,
                match_type: 0,
                condition_value: FWP_VALUE {
                    type_: FWP_V4_ADDR_MASK,
                    value: FWP_VALUE_UNION { v4_addr_mask: addr_mask },
                },
            };

            let proto_cond = FWPM_FILTER_CONDITION {
                field_key: CONDITION_IP_PROTOCOL,
                match_type: 0,
                condition_value: FWP_VALUE {
                    type_: FWP_UINT16,
                    value: FWP_VALUE_UNION { uint16: 17 },
                },
            };

            let conditions = [addr_cond, proto_cond];

            let filter = FWPM_FILTER {
                filter_key: fk,
                display_data: FWPM_DISPLAY_DATA {
                    name: name.as_ptr() as *mut u16,
                    description: desc.as_ptr() as *mut u16,
                },
                flags: 0,
                provider_key: &pk,
                provider_data: [0u8; 16],
                layer_key: ALE_AUTH_CONNECT_V4,
                sub_layer_key: sk,
                weight: FWP_VALUE { type_: FWP_UINT16, value: FWP_VALUE_UNION { uint16: 200 } },
                num_filter_conditions: 2,
                filter_condition: &conditions[0],
                action_type: FWPM_ACTION_PERMIT,
                raw_context: std::ptr::null_mut(),
                reserved1: std::ptr::null_mut(),
                provider_context_key: make_guid(0, 0),
            };

            let ret = unsafe { FwpmFilterAdd0(handle, &filter, std::ptr::null_mut(), std::ptr::null_mut()) };
            if ret != ERROR_SUCCESS {
                return Err(FirewallError::Api(format!("FwpmFilterAdd permit {i}: {ret:#x}")));
            }
        }
        Ok(())
    }
}

impl FirewallController for WfpFirewall {
    fn apply_rules(&self, cidrs: &[IpCidr], _app_path: &str) -> Result<(), FirewallError> {
        let handle = Self::open()?;
        self.clear_rules()?;
        Self::ensure_sublayer(handle)?;
        Self::add_block_filters(handle)?;
        if !cidrs.is_empty() {
            Self::add_permit_filters(handle, cidrs)?;
        }
        Self::close(handle);

        *self.active.lock().unwrap() = true;
        Ok(())
    }

    fn clear_rules(&self) -> Result<(), FirewallError> {
        let handle = Self::open()?;
        unsafe { FwpmSubLayerDeleteByKey0(handle, &sublayer_guid()) };
        Self::close(handle);

        *self.active.lock().unwrap() = false;
        Ok(())
    }

    fn is_active(&self) -> bool {
        *self.active.lock().unwrap()
    }
}
