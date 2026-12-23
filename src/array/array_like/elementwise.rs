use crate::array::array_like::ArrayLike;
use crate::array::array_like::ops::{BinaryOp, UnaryOp};
use crate::array::shape::Shape;
use crate::impl_expr_ops;
use std::marker::PhantomData;

#[derive(Clone, Debug)]
pub struct UnaryElementExpr<Op, A> {
    operand: A,
    phantom_data: PhantomData<Op>,
}

impl<Op, A> UnaryElementExpr<Op, A> {
    pub fn new(operand: A) -> Self {
        UnaryElementExpr {
            operand,
            phantom_data: PhantomData,
        }
    }
}

impl<Op, A> ArrayLike for UnaryElementExpr<Op, A>
where
    A: ArrayLike,
    Op: UnaryOp<A>,
{
    type Item<'item>
        = Op::Output<'item>
    where
        Self: 'item;

    fn shape(&self) -> Shape {
        self.operand.shape()
    }

    fn get(&self, index: usize) -> Self::Item<'_> {
        Op::eval(self.operand.get(index))
    }

    fn rank(&self) -> usize {
        self.operand.rank()
    }

    fn len(&self) -> usize {
        self.operand.len()
    }
}

impl_expr_ops! {
    UnaryElementExpr<Op, A>
    where
        A: ArrayLike,
        Op: UnaryOp<A>,
}

#[derive(Clone, Debug)]
pub struct BinaryElementExpr<Op, A, B> {
    lhs: A,
    rhs: B,
    phantom_data: PhantomData<Op>,
}

impl<Op, A, B> BinaryElementExpr<Op, A, B>
where
    A: ArrayLike,
    B: ArrayLike,
{
    pub fn new(lhs: A, rhs: B) -> Self {
        // todo broadcasting
        assert_eq!(lhs.shape(), rhs.shape());
        BinaryElementExpr {
            lhs,
            rhs,
            phantom_data: PhantomData,
        }
    }
}

impl<Op, A, B> ArrayLike for BinaryElementExpr<Op, A, B>
where
    A: ArrayLike,
    B: ArrayLike,
    Op: BinaryOp<A, B>,
{
    type Item<'item>
        = Op::Output<'item>
    where
        Self: 'item;

    fn shape(&self) -> Shape {
        // todo broadcasting
        self.lhs.shape()
    }

    fn get(&self, index: usize) -> Self::Item<'_> {
        // todo broadcasting
        Op::eval(self.lhs.get(index), self.rhs.get(index))
    }

    fn rank(&self) -> usize {
        self.lhs.rank()
    }

    fn len(&self) -> usize {
        self.lhs.len()
    }
}

impl_expr_ops! {
    BinaryElementExpr<Op, A, B>
    where
        A: ArrayLike,
        B: ArrayLike,
        Op: BinaryOp<A, B>,
}
