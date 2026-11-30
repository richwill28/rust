//! Reference view erasure shared by MIR lowering, MIR validation, and codegen.

use crate::ty::{self, Ty, TyCtxt, TypeFoldable, TypeFolder, TypeSuperFoldable};

impl<'tcx> TyCtxt<'tcx> {
    /// Erases reference views for runtime MIR. Function pointer signatures and type
    /// arguments used for trait selection keep their views.
    pub fn erase_views_for_runtime(self, ty: Ty<'tcx>) -> Ty<'tcx> {
        ty.fold_with(&mut RuntimeTypes { tcx: self })
    }
}

struct RuntimeTypes<'tcx> {
    tcx: TyCtxt<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for RuntimeTypes<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        // Keep the arguments of these types intact. A view can affect which trait
        // impl is selected. On a function pointer, it also determines which aliasing
        // guarantees codegen can use at an indirect call.
        if matches!(
            ty.kind(),
            ty::Adt(..)
                | ty::FnDef(..)
                | ty::FnPtr(..)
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
