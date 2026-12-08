#![no_std]

use core::hash::Hash;
use core::ops;
use core::borrow;
use core::fmt;

use heapless::index_map::FnvIndexMap;

pub mod f32;
pub mod f64;
pub mod i128;
pub mod i64;
pub mod i32;
pub mod i16;
pub mod i8;

#[derive(Debug, Clone)]
pub struct Expr<V, C, N, const SIZE: usize> {
    coeff: FnvIndexMap<V, C, SIZE>,
    value: N,
}

impl<V, C, N, const SIZE: usize> Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    V: Copy,
{
    pub fn vars(&self) -> impl Iterator<Item = V> {
        self.coeff.keys().copied()
    }
}

impl<V, C, N, const SIZE: usize> Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    V: Copy,
    V: fmt::Debug,
    C: Coeff,
{
    /// # Panics
    pub fn new(coeff: &[(V, C)], value: N) -> Self {
        let mut map = FnvIndexMap::new();
        for (id, k) in coeff {
            map.insert(*id, *k).unwrap();
        }
        
        Self {
            coeff: map,
            value,
        }
    }
}

impl<V, C, N, const SIZE: usize> Expr<V, C, N, SIZE>
where
    V: Copy,
    C: Coeff,
    N: Num<C>,
    N: ops::Div<C, Output = N>,
{
    pub fn solution(&self) -> Option<(V, N)> {
        let mut ids = self.coeff.iter();
        let (id, k) = ids.next()?;
        if ids.next().is_none() {
            Some((*id, self.value / *k))
        } else {
            None
        }
    }
}

impl<V, C, N, const SIZE: usize> Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    C: Coeff,
    N: Num<C>,
{
    pub fn normalize<Q>(&mut self, id: &Q)
    where
        V: borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        let k = self.coeff[id];
        if !k.is_one() {
            for kj in self.coeff.values_mut() {
                *kj /= k;
            }
            self.value /= k;
        }
    }
}

impl<V, C, N, const SIZE: usize> Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    C: Coeff,
    C: ops::Mul<N, Output = N>,
    N: Num<C>,
{
    pub fn set<Q>(&mut self, id: &Q, value: N) -> bool
    where
        V: borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        if let Some(k) = self.coeff.swap_remove(id) {
            self.value -= k * value;
            true
        } else {
            false
        }
    }
}

impl<V, C, N, const SIZE: usize> Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    V: Copy,
    C: Coeff,
    N: Num<C>,
{
    pub fn get<Q>(&mut self, id: &Q) -> Option<C>
    where
        V: borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.coeff.get(id).copied()
    }

    /// # Panics
    pub fn pivot<Q>(&mut self, Expr { coeff, value }: &Self, id: &Q)
    where
        V: borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        if let Some(kj) = self.coeff.get(id) {
            let ki = coeff[id];
            
            let k = *kj / ki;

            for (id, ko) in coeff {
                let v = self.coeff.entry(*id).or_default().expect("mem");
                *v -= k * *ko;
            }
            self.coeff.retain(|_, v| !v.is_zero());

            self.value -= *value * k;
        }
    }
}

/// # Panics
pub fn reduce<V, C, N, const SIZE: usize>(exprs: &mut [Expr<V, C, N, SIZE>])
where
    V: Eq + Hash,
    V: Copy,
    C: Coeff,
    N: Num<C>,
{
    let len = exprs.len();
    for i in 0..len {
        let [prefix, target, postfix] = exprs.get_disjoint_mut([0..i, i..i+1, i+1..len]).unwrap();
        
        let pivot = target[0].vars().next().unwrap();

        for expr in prefix.iter_mut().chain(postfix.iter_mut()) {
            expr.pivot(&target[0], &pivot);
        }
    }
}

pub trait Coeff
where
    Self: Sized,
    Self: Copy,
    Self: Default,
    Self: fmt::Debug,
    Self: ops::AddAssign + ops::SubAssign,
    Self: ops::MulAssign + ops::DivAssign,
    Self: ops::Div<Output = Self> + ops::Mul<Output = Self>,
{
    fn is_zero(&self) -> bool;
    fn is_one(&self) -> bool;
    fn is_eq(&self, other: &Self) -> bool;
}

pub trait Num<C>
where
    Self: Sized,
    Self: Copy,
    Self: ops::AddAssign + ops::SubAssign,
    Self: ops::MulAssign<C> + ops::DivAssign<C>,
    Self: ops::Mul<C, Output = Self>,
{
    fn is_eq(&self, other: &Self) -> bool;
}

impl<V, C, N, const SIZE: usize> PartialEq for Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    C: Coeff,
    N: Num<C>,
{
    fn eq(&self, Expr { coeff, value }: &Self) -> bool {
        self.coeff.len() == coeff.len()
            && self.coeff.iter().all(|(id, k)| {
                if let Some(kk) = coeff.get(id) {
                    k.is_eq(kk)
                } else {
                    false
                }
            })
            && self.value.is_eq(value)
    }
}

impl<V, C, N, const SIZE: usize> Eq for Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    C: Coeff,
    N: Num<C>,
{
}

impl<V, C, N, const SIZE: usize> ops::Add for Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    V: Copy,
    C: Coeff,
    N: Num<C>,
{
    type Output = Self;

    fn add(mut self, Expr { coeff, value }: Self) -> Self::Output {
        for (id, k) in coeff {
            let v = self.coeff.entry(id).or_default().expect("mem");
            *v += k;
            if v.is_zero() {
               self.coeff.swap_remove(&id); 
            }
        }

        self.value += value;

        self
    }
}

impl<V, C, N, const SIZE: usize> ops::AddAssign for Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    V: Copy,
    C: Coeff,
    N: Num<C>,
{
    fn add_assign(&mut self, Expr { coeff, value }: Self) {
        for (id, k) in coeff {
            let v = self.coeff.entry(id).or_default().expect("mem");
            *v += k;
            if v.is_zero() {
               self.coeff.swap_remove(&id); 
            }
        }

        self.value += value;
    }
}

impl<V, C, N, const SIZE: usize> ops::Sub for Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    V: Copy,
    C: Coeff,
    N: Num<C>,
{
    type Output = Self;

    fn sub(mut self, Expr { coeff, value }: Self) -> Self::Output {
        for (id, k) in coeff {
            let v = self.coeff.entry(id).or_default().expect("mem");
            *v -= k;
            if v.is_zero() {
               self.coeff.swap_remove(&id); 
            }
        }

        self.value -= value;

        self
    }
}

impl<V, C, N, const SIZE: usize> ops::Div<C> for Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    C: Coeff,
    N: Num<C>,
{
    type Output = Self;

    fn div(mut self, v: C) -> Self::Output {
        self.coeff.retain(|_, k| {
            *k /= v;
            !k.is_zero()
        });
        
        self.value /= v;

        self
    }
}

impl<V, C, N, const SIZE: usize> ops::Mul<C> for &Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    V: Clone,
    C: Coeff,
    N: Num<C>,
{
    type Output = Expr<V, C, N, SIZE>;

    fn mul(self, v: C) -> Self::Output {
        let mut expr = Expr { coeff: self.coeff.clone(), value: self.value };
        
        expr.coeff.retain(|_, k| {
            *k *= v;
            !k.is_zero()
        });
        
        expr.value *= v;

        expr
    }
}

impl<V, C, N, const SIZE: usize> ops::Mul<C> for Expr<V, C, N, SIZE>
where
    V: Eq + Hash,
    V: Clone,
    C: Coeff,
    N: Num<C>,
{
    type Output = Self;

    fn mul(mut self, v: C) -> Self::Output {
        self.coeff.retain(|_, k| {
            *k *= v;
            !k.is_zero()
        });
        
        self.value *= v;

        self
    }
}
