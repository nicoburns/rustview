use jni::Env;
use smallvec::SmallVec;

use crate::view::View;

enum DeferredCallback<'local> {
    Static(fn(&mut Env<'local>, &View<'local>)),
    Dynamic(Box<dyn FnOnce(&mut Env<'local>, &View<'local>)>),
}

pub struct CallbackCtx<'env, 'local> {
    pub env: &'env mut Env<'local>,
    pub view: View<'local>,
    deferred_callbacks: SmallVec<[DeferredCallback<'local>; 4]>,
}

impl<'env, 'local> CallbackCtx<'env, 'local> {
    pub(crate) fn new(env: &'env mut Env<'local>, view: View<'local>) -> Self {
        Self {
            env,
            view,
            deferred_callbacks: SmallVec::new(),
        }
    }

    pub fn push_static_deferred_callback(&mut self, callback: fn(&mut Env<'local>, &View<'local>)) {
        self.deferred_callbacks
            .push(DeferredCallback::Static(callback));
    }

    pub fn push_dynamic_deferred_callback(
        &mut self,
        callback: impl 'static + FnOnce(&mut Env<'local>, &View<'local>),
    ) {
        self.deferred_callbacks
            .push(DeferredCallback::Dynamic(Box::new(callback)));
    }
}

impl CallbackCtx<'_, '_> {
    pub(crate) fn finish(self) {
        for callback in self.deferred_callbacks {
            match callback {
                DeferredCallback::Static(f) => f(self.env, &self.view),
                DeferredCallback::Dynamic(f) => f(self.env, &self.view),
            }
        }
    }
}
