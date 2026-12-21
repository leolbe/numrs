use crate::array::expr::{AddExpr, ArrayExpr, Expr};
use std::ops::Add;

#[macro_export]
macro_rules! impl_expr_ops {
    {
        $name:ident
        $(
            <
            $( $generics:tt ),*
            >
            $( where $( $where_clause:tt )* )?
        )?
    } => {
        impl<$( $($generics,)* )? Rhs> Add<Rhs> for $name $( < $($generics,)* > )?
        where
            Rhs: Expr,
            $( $( $( $where_clause )* )? )?
        {
            type Output = AddExpr<$name $( < $($generics,)* > )?, Rhs>;

            fn add(self, rhs: Rhs) -> Self::Output {
                AddExpr::new(self, rhs)
            }
        }
    };
}

impl_expr_ops! { ArrayExpr<'a, T> }
impl_expr_ops! {
    AddExpr<A, B>
    where
        A::Item: Add<B::Item>,
        A: Expr,
        B: Expr,
}
