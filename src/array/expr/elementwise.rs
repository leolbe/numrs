use crate::array::expr::Expr;
use crate::array::expr::ops::{BinaryOp, UnaryOp};
use crate::array::shape::Shape;
use crate::impl_expr_ops;
use std::marker::PhantomData;

#[derive(Clone, Debug)]
pub struct UnaryElementExpr<Op, A> {
    operand: A,
    phantom_data: PhantomData<Op>,
}

impl<Op, A> UnaryElementExpr<Op, A>
where
    A: Expr,
{
    pub fn new(operand: A) -> Self {
        UnaryElementExpr {
            operand,
            phantom_data: PhantomData,
        }
    }
}

impl<Op, A> Expr for UnaryElementExpr<Op, A>
where
    A: Expr,
    Op: UnaryOp<A::Item>,
{
    type Item = Op::Output;

    fn shape(&self) -> Shape {
        self.operand.shape()
    }

    fn get(&mut self, index: usize) -> Self::Item {
        Op::eval(self.operand.get(index))
    }
}

impl_expr_ops! {
    UnaryElementExpr<Op, A>
    where
        A: Expr,
        Op: UnaryOp<A::Item>,
}

#[derive(Clone, Debug)]
pub struct BinaryElementExpr<Op, A, B> {
    lhs: A,
    rhs: B,
    phantom_data: PhantomData<Op>,
}

impl<Op, A, B> BinaryElementExpr<Op, A, B>
where
    A: Expr,
    B: Expr,
{
    pub fn new(lhs: A, rhs: B) -> Self {
        assert_eq!(lhs.shape(), rhs.shape());
        BinaryElementExpr {
            lhs,
            rhs,
            phantom_data: PhantomData,
        }
    }
}

impl<Op, A, B> Expr for BinaryElementExpr<Op, A, B>
where
    A: Expr,
    B: Expr,
    Op: BinaryOp<A::Item, B::Item>,
{
    type Item = Op::Output;

    fn shape(&self) -> Shape {
        self.lhs.shape()
    }

    fn get(&mut self, index: usize) -> Self::Item {
        Op::eval(self.lhs.get(index), self.rhs.get(index))
    }
}

impl_expr_ops! {
    BinaryElementExpr<Op, A, B>
    where
        A: Expr,
        B: Expr,
        Op: BinaryOp<A::Item, B::Item>,
}
