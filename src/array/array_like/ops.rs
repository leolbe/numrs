use crate::array::array_like::ArrayLike;
use std::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Shl, Shr, Sub};

pub trait UnaryElementOp<T> {
    type Output;

    fn eval(t: T) -> Self::Output;
}

pub trait UnaryOp<A: ArrayLike> {
    type Output<'item>
    where
        A: 'item;

    fn eval<'item>(a: A::Item<'item>) -> Self::Output<'item>
    where
        A: 'item;
}

impl<Op, A> UnaryOp<A> for Op
where
    A: ArrayLike,
    Op: for<'item> UnaryElementOp<A::Item<'item>>,
{
    type Output<'item>
        = <Op as UnaryElementOp<A::Item<'item>>>::Output
    where
        A: 'item;

    fn eval<'item>(a: A::Item<'item>) -> Self::Output<'item>
    where
        A: 'item,
    {
        Op::eval(a)
    }
}

pub trait BinaryElementOp<T, U> {
    type Output;

    fn eval(t: T, u: U) -> Self::Output;
}

pub trait BinaryOp<A: ArrayLike, B: ArrayLike> {
    type Output<'item>
    where
        A: 'item,
        B: 'item;

    fn eval<'item>(a: A::Item<'item>, b: B::Item<'item>) -> Self::Output<'item>;
}

impl<Op, A, B> BinaryOp<A, B> for Op
where
    A: ArrayLike,
    B: ArrayLike,
    Op: for<'item> BinaryElementOp<A::Item<'item>, B::Item<'item>>,
{
    type Output<'item>
        = <Op as BinaryElementOp<A::Item<'item>, B::Item<'item>>>::Output
    where
        A: 'item,
        B: 'item;

    fn eval<'item>(a: A::Item<'item>, b: B::Item<'item>) -> Self::Output<'item> {
        Op::eval(a, b)
    }
}

macro_rules! impl_unary {
    { $Trait:ident::$method:ident, $Op:ident } => {
        #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Default)]
        pub struct $Op;

        impl<T> UnaryElementOp<T> for $Op
        where
            T: $Trait
        {
            type Output = T::Output;

            fn eval(t: T) -> Self::Output {
                $Trait::$method(t)
            }
        }
    };
}

macro_rules! impl_binary {
    { $Trait:ident::$method:ident, $Op:ident } => {
        #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Default)]
        pub struct $Op;

        impl<T, U> BinaryElementOp<T, U> for $Op
        where
            T: $Trait<U>
        {
            type Output = T::Output;

            fn eval(t: T, u: U) -> Self::Output {
                $Trait::$method(t, u)
            }
        }
    }
}

impl_unary! { Neg::neg, NegOp }
impl_unary! { Not::not, NotOp }

impl_binary! { Add::add, AddOp }
impl_binary! { Sub::sub, SubOp }
impl_binary! { Mul::mul, MulOp }
impl_binary! { Div::div, DivOp }
impl_binary! { Rem::rem, RemOp }
impl_binary! { Shl::shl, ShlOp }
impl_binary! { Shr::shr, ShrOp }
impl_binary! { BitAnd::bitand, BitAndOp }
impl_binary! { BitOr::bitor, BitOrOp }
impl_binary! { BitXor::bitxor, BitXorOp }
