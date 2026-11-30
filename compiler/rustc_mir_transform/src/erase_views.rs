//! Removes views from borrow expressions and lowers reference types after borrow checking.
//!
//! This pass is enabled by default. Disable it with `-Zmir-enable-passes=-EraseViews`.

use rustc_middle::mir::visit::{MutVisitor, TyContext};
use rustc_middle::mir::{Body, Location, Rvalue};
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_session::Session;

pub(super) struct EraseViews;

pub(super) fn enabled(sess: &Session) -> bool {
    sess.opts
        .unstable_opts
        .mir_enable_passes
        .iter()
        .rev()
        .find(|(name, _)| name == "EraseViews")
        .is_none_or(|(_, enabled)| *enabled)
}

impl<'tcx> crate::MirPass<'tcx> for EraseViews {
    fn is_enabled(&self, sess: &Session) -> bool {
        enabled(sess)
    }

    fn is_required(&self) -> bool {
        true
    }

    fn run_pass(&self, tcx: TyCtxt<'tcx>, body: &mut Body<'tcx>) {
        EraseViewsVisitor { tcx }.visit_body_preserves_cfg(body);
    }
}

pub(super) fn runtime_ty<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Ty<'tcx> {
    tcx.erase_views_for_runtime(ty)
}

struct EraseViewsVisitor<'tcx> {
    tcx: TyCtxt<'tcx>,
}

impl<'tcx> MutVisitor<'tcx> for EraseViewsVisitor<'tcx> {
    fn tcx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn visit_ty(&mut self, ty: &mut Ty<'tcx>, _: TyContext) {
        *ty = runtime_ty(self.tcx, *ty);
    }

    fn visit_rvalue(&mut self, rvalue: &mut Rvalue<'tcx>, location: Location) {
        if let Rvalue::Ref(_, _, _, view) = rvalue {
            *view = None;
        }
        self.super_rvalue(rvalue, location);
    }
}
