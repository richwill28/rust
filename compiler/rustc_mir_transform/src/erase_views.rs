//! Experimental lowering of checked view references to runtime references.
//!
//! Enabled by default; opt out with `-Zmir-enable-passes=-EraseViews`.
//! Nominal type and instance
//! arguments retain their semantic identity: erasure must not select a different
//! trait implementation. Only the reference representation in MIR is lowered.

use rustc_middle::mir::visit::{MutVisitor, TyContext};
use rustc_middle::mir::{Body, Location, Rvalue};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeFoldable, TypeFolder, TypeSuperFoldable};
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
    ty.fold_with(&mut RuntimeTypes { tcx })
}

struct RuntimeTypes<'tcx> {
    tcx: TyCtxt<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for RuntimeTypes<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        // These arguments determine nominal/instance identity, not just layout.
        if matches!(
            ty.kind(),
            ty::Adt(..)
                | ty::FnDef(..)
                | ty::Closure(..)
                | ty::Coroutine(..)
                | ty::CoroutineClosure(..)
                | ty::CoroutineWitness(..)
                | ty::Alias(..)
                | ty::Dynamic(..)
        ) {
            return ty;
        }
        let ty = ty.super_fold_with(self);
        if let ty::Ref(region, referent, mutability, Some(_)) = *ty.kind() {
            Ty::new_ref(self.tcx, region, referent, mutability, None)
        } else {
            ty
        }
    }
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
