use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::sync::RwLock;

pub trait PropertyType: 'static + Send + Sync + std::fmt::Debug {}
impl<T: 'static + Send + Sync + std::fmt::Debug> PropertyType for T {}

#[derive(Default, Debug)]
pub struct PlanetPropertyRegistry {
    storage: HashMap<TypeId, RwLock<Box<dyn Any + Send + Sync>>>,
}

impl PlanetPropertyRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    #[tracing::instrument]
    pub fn insert<T: PropertyType>(&mut self, value: T) -> Option<T> {
        self.storage
            .insert(TypeId::of::<T>(), RwLock::new(Box::new(value)))
            .and_then(|rwlock| {
                rwlock
                    .into_inner()
                    .ok()
                    .and_then(|boxed| boxed.downcast::<T>().ok().map(|b| *b))
            })
    }

    #[tracing::instrument]
    pub fn get<T: PropertyType>(&self) -> Option<PropertyGuard<'_, T>> {
        self.storage
            .get(&TypeId::of::<T>())
            .map(|rwlock| PropertyGuard {
                guard: rwlock.read().unwrap(),
                _marker: std::marker::PhantomData,
            })
    }

    #[tracing::instrument]
    pub fn get_mut<T: PropertyType>(&self) -> Option<PropertyGuardMut<'_, T>> {
        self.storage
            .get(&TypeId::of::<T>())
            .map(|rwlock| PropertyGuardMut {
                guard: rwlock.write().unwrap(),
                _marker: std::marker::PhantomData,
            })
    }

    #[tracing::instrument]
    pub fn remove<T: PropertyType>(&mut self) -> Option<T> {
        self.storage
            .remove(&TypeId::of::<T>())
            .and_then(|rwlock| {
                rwlock
                    .into_inner()
                    .ok()
                    .and_then(|boxed| boxed.downcast::<T>().ok().map(|b| *b))
            })
    }

    #[tracing::instrument]
    pub fn has<T: PropertyType>(&self) -> bool {
        self.storage.contains_key(&TypeId::of::<T>())
    }
}

pub struct PropertyGuard<'a, T: ?Sized> {
    guard: std::sync::RwLockReadGuard<'a, Box<dyn Any + Send + Sync>>,
    _marker: std::marker::PhantomData<&'a T>,
}

impl<T: PropertyType> Deref for PropertyGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        (**self.guard).downcast_ref::<T>().unwrap()
    }
}

pub struct PropertyGuardMut<'a, T: ?Sized> {
    guard: std::sync::RwLockWriteGuard<'a, Box<dyn Any + Send + Sync>>,
    _marker: std::marker::PhantomData<&'a mut T>,
}

impl<T: PropertyType> Deref for PropertyGuardMut<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        (**self.guard).downcast_ref::<T>().unwrap()
    }
}

impl<T: PropertyType> DerefMut for PropertyGuardMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        (**self.guard).downcast_mut::<T>().unwrap()
    }
}