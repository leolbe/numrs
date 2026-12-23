/// Generate implementations for `std::ops` traits for an expression type. The result types of the
/// implemented operations are other expressions.
///
/// # Example
///
/// To implement `std::ops` traits for `BinaryElementExpr<Op, A, B>` under a set of trait bounds:
///
/// ```rust
/// impl_expr_ops! {
///     BinaryElementExpr<Op, A, B>
///     where
///         A: ArrayLike,
///         B: ArrayLike,
///         Op: BinaryOp<A, B>,
/// }
/// ```
///
/// The `where` clause as well as the generic parameter list can be omitted. This gives a set of
/// implementations like:
///
/// ```rust
/// impl<Op, A, B> Not for BinaryElementExpr<Op, A, B>
/// where
///     A: ArrayLike,
///     B: ArrayLike,
///     Op: BinaryOp<A, B>,
/// {
///     type Output = UnaryElementExpr<NotOp, BinaryElementExpr<Op, A, B>>;
///     fn not(self) -> Self::Output {
///         UnaryElementExpr::new(self)
///     }
/// }
///
/// // ...
/// ```
#[macro_export]
macro_rules! impl_expr_ops {
    {
        $Name:ident
        $(
            < $( $generics:tt ),* >
            $( where $( $where_clause:tt )* )?
        )?
    } => {
        $crate::impl_expr_ops! {
            @unary
            $Name
            ( $( $( $generics, )* )? )
            ( $( $( $( $where_clause )* )? )? )
            Neg::neg NegOp
            Not::not NotOp
        }

        $crate::impl_expr_ops! {
            @binary
            $Name
            ( $( $( $generics, )* )? )
            ( $( $( $( $where_clause )* )? )? )
            Add::add AddOp
            Sub::sub SubOp
            Mul::mul MulOp
            Div::div DivOp
            Rem::rem RemOp
            Shl::shl ShlOp
            Shr::shr ShrOp
            BitAnd::bitand BitAndOp
            BitOr::bitor BitOrOp
            BitXor::bitxor BitXorOp
        }
    };

    {
        @unary
        $Name:ident
        $generics:tt
        $where_clause:tt
        $(
            $Trait:ident::$method:ident $Op:ident
        )*
    } => {
        $(
            $crate::impl_expr_ops! {
                @unary_unpack
                $Name
                $generics
                $where_clause
                $Trait::$method $Op
            }
        )*
    };

    {
        @unary_unpack
        $Name:ident
        ( $( $generics:tt )* )
        ( $( $where_clause:tt )* )
        $Trait:ident::$method:ident $Op:ident
    } => {
        impl< $( $generics )* > std::ops::$Trait for $Name< $( $generics )* >
        where
            $( $where_clause )*
        {
            type Output = $crate::array::array_like::elementwise::UnaryElementExpr<
                $crate::array::array_like::ops::$Op,
                $Name< $( $generics )* >
            >;

            fn $method(self) -> Self::Output {
                $crate::array::array_like::elementwise::UnaryElementExpr::new(self)
            }
        }
    };

    (
        @binary
        $Name:ident
        $generics:tt
        $where_clause:tt
        $(
            $Trait:ident::$method:ident $Op:ident
        )*
    ) => {
        $(
            $crate::impl_expr_ops! {
                @binary_unpack
                $Name
                $generics
                $where_clause
                $Trait::$method $Op
            }
        )*
    };

    {
        @binary_unpack
        $Name:ident
        ( $( $generics:tt )* )
        ( $( $where_clause:tt )* )
        $Trait:ident::$method:ident $Op:ident
    } => {
        impl< $( $generics )* Rhs> std::ops::$Trait<Rhs> for $Name< $( $generics )* >
        where
            Rhs: $crate::array::array_like::ArrayLike,
            $( $where_clause )*
        {
            type Output = $crate::array::array_like::elementwise::BinaryElementExpr<
                $crate::array::array_like::ops::$Op,
                $Name< $( $generics )* >,
                Rhs
            >;

            fn $method(self, rhs: Rhs) -> Self::Output {
                $crate::array::array_like::elementwise::BinaryElementExpr::new(self, rhs)
            }
        }
    };
}
