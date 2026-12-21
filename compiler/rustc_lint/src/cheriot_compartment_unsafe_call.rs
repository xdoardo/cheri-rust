use rustc_abi::ExternAbi;
use rustc_hir::def_id::LOCAL_CRATE;
use rustc_lint_defs::{declare_lint, declare_lint_pass};
use rustc_middle::ty;

use crate::diagnostics::CHERIoTLeakyCrossCompartmentCall;
use crate::{LateContext, LateLintPass, LintContext};

declare_lint! {
    /// FIXME(xdoardo): description of the lint
    pub CHERIOT_COMPARTMENT_CALL_MAY_LEAK,
    Deny,
    "detects calls of compartment entry-points that may be monomorphised or inlined in the current crate",
}

declare_lint_pass!(CHERIoTCompartmentUnsafeCall => [CHERIOT_COMPARTMENT_CALL_MAY_LEAK]);

impl<'tcx> LateLintPass<'tcx> for CHERIoTCompartmentUnsafeCall {
    #[inline(always)]
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx rustc_hir::Expr<'tcx>) {
        if cx.tcx.sess.target.os != rustc_target::spec::Os::CHERIoTRTOS
            || cx.get_lint_level_spec(CHERIOT_COMPARTMENT_CALL_MAY_LEAK).is_allow()
        {
            return;
        }

        let (fn_abi, def_id) = match expr.kind {
            rustc_hir::ExprKind::Call(expr, _) => {
                let callee = cx.typeck_results().expr_ty_adjusted(expr);
                match *callee.kind() {
                    ty::FnDef(def_id, _) => (callee.fn_sig(cx.tcx).abi(), def_id),
                    _ => {
                        return;
                    }
                }
            }
            rustc_hir::ExprKind::MethodCall(..) => {
                let Some(def_id) = cx.typeck_results().type_dependent_def_id(expr.hir_id) else {
                    return;
                };

                (cx.tcx.fn_sig(def_id).skip_binder().abi(), def_id)
            }
            _ => {
                return;
            }
        };

        if !matches!(fn_abi, ExternAbi::C { .. })
            && cx
                .tcx
                .cheriot_compartment_of_crate(def_id.krate)
                .is_some_and(|v| Some(v) != cx.tcx.cheriot_compartment_of_crate(LOCAL_CRATE))
        {
            cx.emit_span_lint(
                CHERIOT_COMPARTMENT_CALL_MAY_LEAK,
                expr.span,
                CHERIoTLeakyCrossCompartmentCall {},
            );
        }
    }
}
