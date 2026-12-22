use std::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Shl, Shr, Sub};

pub trait UnaryOp<T> {
    type Output;

    fn eval(t: T) -> Self::Output;
}

pub trait BinaryOp<T, U> {
    type Output;

    fn eval(t: T, u: U) -> Self::Output;
}

macro_rules! impl_unary {
    { $Trait:ident::$method:ident, $Op:ident } => {
        #[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Default)]
        pub struct $Op;

        impl<T> UnaryOp<T> for $Op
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

        impl<T, U> BinaryOp<T, U> for $Op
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
