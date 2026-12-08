use std::collections::HashMap;
use core::hash::Hash;
use core::ops;

#[derive(Debug, Clone)]
pub struct Expr<V, C, N> {
    coeff: HashMap<V, C>,
    value: N,
}

impl<V, C, N> Expr<V, C, N> {
    pub fn new<IH>(coeff: IH, value: N) -> Self
    where
        IH: Into<HashMap<V, C>>,
    {
        Self {
            coeff: coeff.into(),
            value,
        }
    }
}

impl<V, C, N> Expr<V, C, N>
where
    C: Coeff,
    N: Num<C>,
{
    pub fn result(&self) -> Option<(&V, N)> {
        let mut ids = self.coeff.iter();
        let (id, k) = ids.next()?;
        if k.is_one() && ids.next().is_none() {
            Some((id, self.value))
        } else {
            None
        }
    }
}

impl<V, C, N> Expr<V, C, N>
where
    V: Eq + Hash,
    C: Coeff,
    C: ops::Mul<N, Output = N>,
    N: Num<C>,
{
    pub fn set<Q>(&mut self, id: &Q, value: N) -> bool
    where
        V: std::borrow::Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        if let Some(k) = self.coeff.remove(id) {
            self.value -= k * value;
            true
        } else {
            false
        }
    }
}

pub trait Coeff
where
    Self: Sized,
    Self: Copy,
    Self: Default,
    Self: ops::AddAssign + ops::SubAssign,
    Self: ops::MulAssign + ops::DivAssign,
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
{
    fn is_eq(&self, other: &Self) -> bool;
}

impl<V, C, N> PartialEq for Expr<V, C, N>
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

impl<V, C, N> Eq for Expr<V, C, N>
where
    V: Eq + Hash,
    C: Coeff,
    N: Num<C>,
{
}

impl<V, C, N> ops::Add for Expr<V, C, N>
where
    V: Eq + Hash,
    C: Coeff,
    N: Num<C>,
{
    type Output = Self;

    fn add(mut self, Expr { coeff, value }: Self) -> Self::Output {
        for (id, k) in coeff {
            *self.coeff.entry(id).or_default() += k;
        }

        self.coeff.retain(|_, v| !v.is_zero());

        self.value += value;

        self
    }
}

impl<V, C, N> ops::Sub for Expr<V, C, N>
where
    V: Eq + Hash,
    C: Coeff,
    N: Num<C>,
{
    type Output = Self;

    fn sub(mut self, Expr { coeff, value }: Self) -> Self::Output {
        for (id, k) in coeff {
            *self.coeff.entry(id).or_default() -= k;
        }

        self.coeff.retain(|_, v| !v.is_zero());

        self.value -= value;

        self
    }
}

impl<V, C, N> ops::Div<C> for Expr<V, C, N>
where
    V: Eq + Hash,
    C: Coeff,
    N: Num<C>,
{
    type Output = Self;

    fn div(mut self, v: C) -> Self::Output {
        for k in self.coeff.values_mut() {
            *k /= v;
        }

        self.value /= v;

        self
    }
}

impl<V, C, N> ops::Mul<C> for Expr<V, C, N>
where
    V: Eq + Hash,
    C: Coeff,
    N: Num<C>,
{
    type Output = Self;

    fn mul(mut self, v: C) -> Self::Output {
        for k in self.coeff.values_mut() {
            *k *= v;
        }

        self.value *= v;

        self
    }
}

impl Coeff for f64 {
    fn is_zero(&self) -> bool {
        self.abs() < 1e-6
    }

    fn is_one(&self) -> bool {
        (self - 1.0).abs() < 1e-6
    }

    fn is_eq(&self, other: &Self) -> bool {
        (self - other).abs() < 1e-6
    }
}

impl Num<f64> for f64 {
    fn is_eq(&self, other: &Self) -> bool {
        (self - other).abs() < 1e-6
    }
}

impl Coeff for f32 {
    fn is_zero(&self) -> bool {
        self.abs() < 1e-6
    }

    fn is_one(&self) -> bool {
        (self - 1.0).abs() < 1e-6
    }

    fn is_eq(&self, other: &Self) -> bool {
        (self - other).abs() < 1e-6
    }
}

impl Num<f32> for f32 {
    fn is_eq(&self, other: &Self) -> bool {
        (self - other).abs() < 1e-6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_f64() {
        let mut a = Expr::new([("x", 1.0f64), ("y", 1.0)], 1.0f64);
        let b = Expr::new([("x", 1.0), ("y", -1.0)], 3.0);

        let r = a.clone() + b;
        assert_eq!(r, Expr::new([("x", 2.0)], 4.0));

        assert!(r.result().is_none());

        let r = r / 2.0;
        assert_eq!(r, Expr::new([("x", 1.0)], 2.0));

        assert_eq!(r.result(), Some((&"x", 2.0)));

        a.set("x", 2.0);
        assert_eq!(a.result(), Some((&"y", -1.0)));
    }

    #[test]
    fn test_simple_f32() {
        let mut a = Expr::new([("x", 1.0f32), ("y", 1.0)], 1.0f32);
        let b = Expr::new([("x", 1.0), ("y", -1.0)], 3.0);

        let r = a.clone() + b;
        assert_eq!(r, Expr::new([("x", 2.0)], 4.0));

        assert!(r.result().is_none());

        let r = r / 2.0;
        assert_eq!(r, Expr::new([("x", 1.0)], 2.0));

        assert_eq!(r.result(), Some((&"x", 2.0)));

        a.set("x", 2.0);
        assert_eq!(a.result(), Some((&"y", -1.0)));
    }
}
