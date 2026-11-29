/*!
Module for Hex Graph with double coordinates.
It supports [`OddR`], [`EvenR`](super::shapes::EvenR), [`OddQ`](super::shapes::OddQ) and [`EvenQ`](super::shapes::EvenQ).
The coordinate is doubled horizontally for the R (pointy-top) shapes, and vertically for the Q (flat-top) shapes.
*/

mod shapes;
use super::shapes::OddR;
use crate::lattice_abstract::LatticeGraph;
#[cfg(feature = "const-generic-wrap")]
pub use shapes::ConstDoubleCoordShape;
pub use shapes::{DoubleCoord, DoubleCoordShape};
///Hex Graph with double coordinates.
pub type HexGraph<N, E, B = OddR, L = (), H = usize, V = usize> =
    LatticeGraph<N, E, DoubleCoordShape<B, L, H, V>>;
///Hex Graph with double coordinates. The size is const fixed.
#[cfg(feature = "const-generic-wrap")]
pub type HexGraphConst<N, E, B, const H: usize, const V: usize> =
    LatticeGraph<N, E, ConstDoubleCoordShape<B, (), H, V>>;
