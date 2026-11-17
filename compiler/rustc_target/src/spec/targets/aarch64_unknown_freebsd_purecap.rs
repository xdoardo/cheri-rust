use crate::spec::base::freebsd;
use crate::spec::{
    Arch, Cc, CfgAbi, Lld, LlvmAbi, MergeFunctions, Target, TargetMetadata, TargetOptions,
};

pub(crate) fn target() -> Target {
    Target {
        data_layout: "e-m:e-pf200:128:128:128:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-A200-P200-G200".into(),
        llvm_target: "aarch64-unknown-freebsd".into(),
        metadata: TargetMetadata {
            description: Some("ARM64 FreeBSD Morello".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(true),
        },
        pointer_width: 128,
        arch: Arch::AArch64,
        options: TargetOptions {
            address_width: Some(64),
            features: "+morello,+c64".into(),
            linker: None,
            linker_flavor: crate::spec::LinkerFlavor::Gnu(Cc::No, Lld::Yes),
            llvm_abiname: LlvmAbi::Purecap,
            cfg_abi: CfgAbi::Purecap,
            max_atomic_width: Some(128),
            // FIXME: figure out why this optimisation causes crashes when building libc.
            merge_functions: MergeFunctions::Disabled,
            ..freebsd::opts()
        },
    }
}
