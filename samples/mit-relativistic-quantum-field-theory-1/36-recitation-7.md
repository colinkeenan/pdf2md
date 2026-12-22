[← Recitation 6](35-recitation-6.md) · [Contents](00-contents.md) · [Recitation 8 →](37-recitation-8.md)

---

# Recitation 7

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_rec07.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-recitation-7"></a>Recitation 7

**Wentao Cui**

**April 7, 2023**

</div>

<a id="01-representations-of-the-lorentz-group"></a>

## 1 Representations of the Lorentz Group

```math
\begin{array}{ll}
\text{The} & \text{Lorentz Group} \\ 
\text{The} & \text{ Lorentz } \text{ algebra } \mathfrak{so} ( 1 , 3 ) \text{ is } \text{ generated } \text{ by } \text{ the } \text{ set } \text{ of } \text{ infnitesimal } \text{ boosts } \text{ and } \text{ rotations } . \text{ Equivalently } , \text{ it } \\ 
\text{can} & \text{ be } \text{ defned } \text{ by } \text{ the } \text{ commutation } \text{ relations } \text{ obeyed } \text{ by } \text{ the } \text{ generators } ( \mathcal{J}^{\lambda \rho} )^{\mu}{}_{\nu} : \\ 
\end{array}
```

```math
[ \mathcal{J}^{\alpha \beta} , \mathcal{J}^{\rho \sigma} ] = i ( \eta^{\alpha \sigma} \mathcal{J}^{\beta \rho} - \eta^{\alpha \rho} \mathcal{J}^{\beta \sigma} - \eta^{\beta \sigma} \mathcal{J}^{\alpha \rho} + \eta^{\beta \rho} \mathcal{J}^{\alpha \sigma} )
```

To get an element of the Lorentz group, we can exponentiate some linear combination of these generators.

```math
\Lambda = \exp \left( - \frac{i}{2} \omega_{\alpha \beta} \mathcal{J}^{\alpha \beta} \right)
```

The Lorentz algebra is an example of what we call a Lie algebra, defned by some generators, their linear combinations, and a commutator or ‘Lie bracket’. The Lorentz group is the exponential of the algebra, or equivalently the algebra is the set of infnitesimal elements of the group.

Representations<br>
A representation of the Lorentz algebra is a map from $`\mathfrak{so} ( 1 , 3 )`$ into matrices in a way that preserves the central commutation relation above. It provides an explicit realization of the algebra into a set of matrices that we can manipulate. More formally, a representation is a map $`d`$: $`\mathfrak{so} ( 1 , 3 ) \to \mathfrak{gl} ( V )`$ such that

```math
[ d ( \mathcal{J}^{\alpha \beta} ) ,d ( \mathcal{J}^{\rho \sigma} ) ] = d ( [ \mathcal{J}^{\alpha \beta} , \mathcal{J}^{\rho \sigma} ] )
```

Here $`\mathfrak{gl} ( V )`$ is the space of linear transformations of a vector space $`V`$, itself equivalent to the space of matrices acting on $`V`$. To give a representation then, is to prescribe the vector space $`V`$ along with the action of the generators (i.e. their matrix forms). Sometimes their matrix forms are clear from context, so we denote a representation by just $`V`$.

Any representation of the algebra $`\mathfrak{so} ( 3 , 1 )`$ induces a representation $`D`$ : SO$`( 1 , 3 ) \to`$ GL$`( V )`$ of the Lorentz group by exponentiating:

```math
D ( \Lambda ) = \exp \left( - \frac{i}{2} \omega_{\rho \sigma} d ( \mathcal{J}^{\rho \sigma} ) \right) , \quad D ( \Lambda_{1} ) D ( \Lambda_{2} ) = D ( \Lambda_{1} \Lambda_{2} )
```

Here GL$`( n )`$ is the space of invertible matrices. The proof of the second equation amounts to the Baker-Campbell-Hausdorf formula.

```math
\begin{array}{ll}
\text{Field} & \text{Representations} \\ 
\text{This} & \text{holds for general representations. Now we can talk about the representations formed by the set of} \\ 
\text{some} & \text{ felds } \{ \Phi_{a} ( x ) \} = V . \text{ The } \text{ action } \text{ of } \text{ the } \text{ Lorentz } \text{ group } \text{ is } \text{ given } \text{ by } \\ 
\end{array}
```

```math
D ( \Lambda )^{ab} \Psi^{b} ( \Lambda^{- 1} x )
```

<div align="right"><a href="pdf/mit8_323_s23_rec07.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_rec07.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

Another way of saying this is that this is how our feld transforms under a Lorentz transformation. The transformation of the spacetime location is given by the inverse of the transformation, which should be familiar from working with scalar felds. We also transform the internal indices, which depend on the representation that the feld lives in: examples include scalars, vectors, and tensors, which are given by

```math
\phi ( x ) \to \phi ( \Lambda^{- 1} x ) , \quad A^{\mu} ( x ) \to \Lambda^{\mu}{}_{\nu} A^{\nu} ( \Lambda^{- 1} x ) , \quad T^{\mu \nu} \to \Lambda^{\mu}{}_{\alpha} \Lambda^{\nu}{}_{\beta} T^{\alpha \beta} ( \Lambda^{- 1} x )
```

The scalar has 1 component, the vector has 4 components, and the tensor has 16. For this reason, we often denote these representations by **1**, **4**, **16**. Comparing this to the general equation, we have $`D_{\mathbf{1}} ( \Lambda ) = 1`$, $`D_{\mathbf{4}} ( \Lambda ) = \Lambda^{\mu}{}_{\nu} , D_{\mathbf{1 6}} ( \Lambda ) = \Lambda^{\mu}{}_{\alpha} \Lambda^{\nu}{}_{\beta}`$.

Irreducible Representations<br>
Not all representations are created equal: some are simpler than others, and serve as ‘building blocks’ from which we can construct all the representations we care about. To talk about these, we frst introduce the notion of an invariant subspace $`W`$, or ideal, of a representation $`V`$ as one that is mapped to itself under all Lorentz transformations. That is,

```math
D ( \Lambda ) W = \{ D ( \Lambda ) w, w \in W \}\subseteq W
```

If $`W \subseteq V`$ is invariant, it’s not hard to show that $`W^{\perp}`$ is also invariant, and thus one can decompose $`V`$ into a direct sum:

```math
V = W \oplus W^{\perp}
```

If each subspace is invariant, the action of the Lorentz group acts independently on each subspace, with no mixing. Viewing the $`D ( \Lambda )`$’s as matrices acting on $`V`$, this means that we can block diagonalize all the matrices at once, as of-diagonal terms correspond to mixing between $`W`$ and $`W^{\perp}`$. Obviously $`V`$ and $`∅`$ are always invariant, these are the trivial invariant subspaces of $`V`$.

A representation is irreducible (irrep.) if there are no non-trivial invariant subspaces. That is, we cannot block diagonalize all $`D ( \Lambda )`$’s at once, meaning one cannot factor $`V`$ into smaller building block representations. In this sense, you may think of irreps as prime numbers. Let us see whether our familiar scalar, vector, and 2-tensor feld representations are irreducible.

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Scalars. All Lorentz transformations act trivially as the identity on a dimension 1 object, the matrix is just (1). There are no non-trivial subspaces, so **1** is an irrep.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>Vectors. This is the representation **4**. It is irreducible, as one cannot simultaneously block diagonalize the rotations and boosts. It is called the fundamental representation.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>Tensors. This is the representation **16**. It has 3 invariant subspaces.

**1**: The scalar subspace, given by span $`\{ \eta^{\mu \nu} \}`$; this is left invariant under Lorentz by defnition.

```math
( D_{\mathbf{1 6}} ( \Lambda ) \eta )^{\mu \nu} = \Lambda^{\mu}{}_{\alpha} \Lambda^{\nu}{}_{\beta} \eta^{\alpha \beta} = \eta^{\mu \nu}
```

**6**: The space of antisymmetric tensors of dimension 6, $`B^{\mu \nu} = - B^{\nu \mu}`$. One can check:

```math
( D_{\mathbf{1 6}} ( \Lambda ) B )^{\mu \nu} : = \Lambda^{\mu}{}_{\alpha} \Lambda^{\nu}{}_{\beta} B^{\alpha \beta} = - \Lambda^{\mu}{}_{\alpha} \Lambda^{\nu}{}_{\beta} B^{\beta \alpha} = - ( D_{\mathbf{1 6}} ( \Lambda ) B )^{\nu \mu}
```

It turns out that the **6** decomposes into 2 invariant dimension 3 subspaces, **6** = **3** $`\oplus`$ **3̄** Here the **3** and **3̄** are self-dual and anti-self-dual tensors, i.e. $`G^{\mu \nu} = \pm i\epsilon_{\mu \nu \rho \sigma} G^{\rho \sigma}`$.

**9**: The space of symmetric tensors of dimension 10, $`S^{\mu \nu} = S^{\nu \mu}`$.

In total, the decomposition of the tensor representation into irreps is thus

```math
\mathbf{1 6} = \mathbf{1} \oplus \mathbf{3} \oplus \mathbf{\bar{3}} \oplus \mathbf{9}
```

</div>

Our goal is to classify all the irreducible representations of the Lorentz group. once we do this, we can build any other representation we care about.

<div align="right"><a href="pdf/mit8_323_s23_rec07.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_rec07.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

Before doing this for the Lorentz group, let us frst turn to a simpler example which you should all be familiar with, SU(2). This is the Lie group of $`2 \times 2`$ unitary matrices with unit determinant,

```math
\text{ SU } ( 2 ) = \{ U \in M_{2 \times 2} ( \mathbb{C} ) , \quad U^{\dagger} U = UU^{\dagger} = 1 , \quad \det U = 1 \}
```

The corresponding Lie algebra is $`\mathfrak{su} ( 2 ) .`$ It has 3 generators, $`\{ J_{1} ,J_{2} ,J_{3} \}`$ satisfying the relation

```math
[ J_{i} ,J_{j} ] = i\epsilon_{ijk} J_{k}
```

Exponentiating this algebra gives SU(2): any group element can be written as $`U = e^{i\theta_{i} J_{i}}`$. It’s often easier to look for representations of the algebra instead of the group, so we will look for all irreducible representations of $`\mathfrak{su} ( 2 ) .`$ Exponentiating these, we can recover all the irreducible representations of SU(2). That is, we look for a set of $`r \times r`$ matrices $`d_{s} ( J_{i} )`$ satisfying the above commutation relation, that cannot be simultaneously block diagonalized.

The classifcation is simple. There is a unique $`\mathfrak{su} ( 2 )`$ irrep for each dimension $`r \geq 1`$. These correspond to particles of diferent spins, which is made clear by defning $`l = ( r - 1 ) / 2 \in \{ 0 , \tfrac{1}{2} , 1 , \tfrac{3}{2} ,\dots \}`$. In this context $`r = 2 l + 1`$ is the number of orthogonal states a spin $`l`$ particle can have, often labelled $`m = - l, . . . l`$.

What are the $`r \times r`$ matrices that satisfy our commutation relation? For spin-0 the matrix is trivial, $`d_{0} ( J_{1} ,J_{2} ,J_{3} ) =`$ (0): angular momentum acts trivially. For spin-1$`/ 2 , r = 2`$, and the matrices are given by the familiar Paulis. The objects on which these act form a vector space, and are called Pauli spinors.

```math
d_{1 / 2} ( J_{1} ,J_{2} ,J_{3} ) = \frac{1}{2} ( \sigma_{1} ,\sigma_{2} ,\sigma_{3} ) = \frac{1}{2} \left( \begin{pmatrix} 0 & 1 \\ 1 & 0 \end{pmatrix} , \begin{pmatrix} 0 & - i \\ i & 0 \end{pmatrix} , \begin{pmatrix} 1 & 0 \\ 0 , & - 1 \end{pmatrix} \right)
```

In $`d \geq 3`$, we have generalizations of the Pauli matrices. These are called Wigner $`D`$-matrices, and are given by

<!-- pdf2md:fix d_{l} ( J_{1} ) \propto \begin{pmatrix} 0 & 1 & & \\ 1 & 0 & 1 & \\ & 1 & 0 & \ddots \\ & & \ddots & \ddots \end{pmatrix} \quad d_{l} ( J_{2} ) \propto \begin{pmatrix} 0 & - i & & \\ i & 0 & - i & \\ & i & 0 & \ddots \\ & & \ddots & \ddots \end{pmatrix} \quad d_{l} ( J_{3} ) = \text{ diag } ( - l, - 1 + 1 ,\dots ,l - 1 ,l ) -->

```math
d_{l} ( J_{1} ) \propto \begin{pmatrix} 0 & 1 & & \\ 1 & 0 & 1 & \\ & 1 & 0 & \ddots \\ & & \ddots & \ddots \end{pmatrix} \quad d_{l} ( J_{2} ) \propto \begin{pmatrix} 0 & - i & & \\ i & 0 & - i & \\ & i & 0 & \ddots \\ & & \ddots & \ddots \end{pmatrix} \quad d_{l} ( J_{3} ) = \text{ diag } ( - l, - 1 + 1 ,\dots ,l - 1 ,l )
```

To summarize: all irreducible representations of $`\mathfrak{su} ( 2 )`$ are classifed by an integer $`l \geq 1`$ representing its dimension. Exponentiating them gives representations of SU(2).

<a id="03-classifcation-of-irreducible-representations-of-the-lorentz-group"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="pdf-p3" href="pdf/mit8_323_s23_rec07.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[PDF p. 3]</sup></a> <sup>Interlude: SU(2)</sup>

## 3 Classifcation of Irreducible Representations of the Lorentz Group

### <a id="s-3-1-the-classifcation"></a>3.1 The Classifcation

Now we’ve built up enough foundations to perform our classifcation. This hinges on one fact which we will show–the Lorentz algebra looks like 2 copies of $`\mathfrak{su} ( 2 ) .`$

We often think of the Lorentz algebra $`\mathfrak{so} ( 1 , 3 )`$ being generated by the rotations and boosts $`J_{i}`$ and $`K_{i}`$. We will work in an alternative basis $`\{ J_{i}^{\pm} \}`$, given by the generators

```math
J_{i}^{\pm} : = \frac{1}{2} ( J_{i} \pm iK_{i} )
```

```math
3
```

<div align="right"><a href="pdf/mit8_323_s23_rec07.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_rec07.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

Using the commutation relations of rotations and boosts, we can compute the commutators in this basis:

<!-- pdf2md:fix [ J_{i}^{\pm} ,J_{j}^{\pm} ] = i\epsilon_{ijk} J_{k}^{\pm} , \quad [ J_{i}^{\pm} ,J_{j} ] = 0 -->

```math
[ J_{i}^{\pm} ,J_{j}^{\pm} ] = i\epsilon_{ijk} J_{k}^{\pm} , \quad [ J_{i}^{\pm} ,J_{j}^{\mp} ] = 0
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The ∓ on the last J was missing.

This form is particularly insightful, and should be familiar. Namely, we have 2 copies $`\{ J_{i}^{+} \}`$ and $`\{ J_{i}^{-} \}`$ of the $`\mathfrak{su} ( 2 )`$ algebra, which are completely decoupled. We have thus shown the result

<!-- pdf2md:fix \mathfrak{so} ( 1 , 3 ) \sim = \mathfrak{su} ( 2 ) \oplus \mathfrak{su} ( 2 ) -->

```math
\mathfrak{so} ( 1 , 3 ) \cong \mathfrak{su} ( 2 ) \oplus \mathfrak{su} ( 2 )
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The sign ≅ had come out as its two parts.

How do we classify irreps of a direct product? Generally, we may have something like $`\mathfrak{h} = \mathfrak{h}_{1} \oplus \mathfrak{h}_{2}`$ where we know the irreps of $`\mathfrak{h}_{1 , 2}`$ as $`\{ d_{a}^{1} ,V_{a} \}`$ and $`\{ d_{b}^{2} ,W_{b} \}`$. The irreps of the larger algebra is given by the tensor product: $`\{ d_{a}^{1} \otimes d_{b}^{2} ,V_{a} \otimes W_{b} \}`$. Practically, this means that we take the tensor product of the vector spaces on which they act, and the tensor product of the matrices as well. The irreps of $`\mathfrak{g}`$ are then labelled by the pair $`( a, b )`$.

Let us return to the Lorentz algebra. We know the irreps of $`\mathfrak{su} ( 2 )`$ are labelled by a non-negative half-integer. The irreps of $`\mathfrak{so} ( 1 , 3 )`$ then, are labelled by a pair $`( j_{+} ,j_{-} )`$, for $`j_{+} ,j_{-} \in \{ 0 , \tfrac{1}{2} , 1 ,\dots \}`$. By the usual rules of the vector space tensor product, the dimension is given by the product of the $`j_{+}`$ and $`j_{-}`$ dimensions:

```math
\dim ( d_{j_{+} ,j_{-}} ) = ( 2 j_{+} + 1 ) ( 2 j_{-} + 1 )
```

In this notation, we may now write the Lorentz scalar as **1** $`= ( 0 , 0 ) ,`$ the vector as **4** $`= ( \tfrac{1}{2} , \tfrac{1}{2} )`$, and the tensor as **16** = **1** + **3** + **3̄** + **9** $`= ( 0 , 0 ) + ( 0 , 1 ) + ( 1 , 0 ) + ( 1 , 1 ) .`$

If $`j_{+} + j_{-}`$ is an integer we call this a tensor representation, and if it a half-integer we call it a spinor representation.

### <a id="s-3-2-what-is-a-spinor"></a>3.2 What is a Spinor?

The simplest spinor representations are $`d_{L} = ( \tfrac{1}{2} , 0 )`$ and $`d_{R} = ( 0 , \tfrac{1}{2} )`$. We call these the left and right-handed Weyl spinor representations, the reason we call them left and right will be explained next lecture. One transforms as a Pauli spinor under $`J_{i}^{+}`$ but as a scalar (trivially) under $`J_{i}^{-}`$, while the other does the opposite. That is,

```math
d_{L} ( J_{i}^{+} ) = \tfrac{1}{2} \sigma , \quad d_{L} ( J_{i}^{-} ) = 0 , \quad d_{L} ( J_{i} ) = \frac{1}{2} \sigma_{i} , \quad d_{L} ( K ) = - \frac{i}{2} \sigma_{i}
```

Or, written in another way, the matrix representation of each generator is as follows.

```math
d_{L} ( \mathcal{J}^{\mu \nu} ) = \frac{1}{2} \begin{pmatrix} 0 & - i\sigma_{1} & - i\sigma_{2} & - i\sigma_{3} \\ i\sigma_{1} & 0 & \sigma_{3} & - \sigma_{2} \\ i\sigma_{2} & - \sigma_{3} & 0 & \sigma_{1} \\ i\sigma_{3} & \sigma_{2} & - \sigma_{1} & 0 \end{pmatrix}
```

Both $`d_{L}`$ and $`d_{R}`$ are 2-dimensional representations. One describes left-handed spin-1/2 particles, while the other describes right-handed spin-1/2 particles. If we want particles that are not chiral, and also have a mass term, we can take their direct sum, which is called the Dirac representation.

```math
s = d_{L} \oplus d_{R} = ( \tfrac{1}{2} , 0 ) \oplus ( 0 , \tfrac{1}{2} )
```

Note that it is not irreducible, and has dimension 2 + 2 = 4. That is, Dirac spinors are 4 component felds. Using the matrices above, it is straightforwards to show that for the Dirac representation,

```math
d ( \mathcal{J}^{\mu \nu} ) = - \frac{i}{4} [ \sigma^{\mu} ,\sigma^{\nu} ] = \Sigma^{\mu \nu}
```

<div align="right"><a href="pdf/mit8_323_s23_rec07.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_rec07.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

which you should be familiar with from lecture. This consistency check shows that the bispinor representation describes the Dirac particles discussed in class. To obtain the irreps of the Lorentz group, we just exponentiate the irreps of the Lorentz algebra. For instance, for the Dirac representation we have:

```math
S ( \Lambda ) = e^{- \tfrac{i}{2} \omega_{\mu \nu} d ( \mathcal{J}^{\mu \nu} )} = e^{- \tfrac{i}{2} \omega_{\mu \nu} \Sigma^{\mu \nu}}
```

To conclude, we list out the low dimensional representations of the Lorentz group.

Representation $`( j_{+} ,j_{-} )`$ Dimension Irrep? (Beyond) SM Fields<br>
Scalar $`( 0 , 0 )`$ 1 Y Higgs, (Dilaton), (Axion)<br>
Left Weyl $`( \tfrac{1}{2} , 0 )`$ 2 Y Left-handed Neutrinos<br>
Right Weyl $`( 0 , \tfrac{1}{2} )`$ 2 Y (Right-handed Neutrinos) Dirac/bispinor $`( \tfrac{1}{2} , 0 ) \oplus ( 0 , \tfrac{1}{2} )`$ 4 N Electrons, Quarks<br>
Vector $`( \tfrac{1}{2} , \tfrac{1}{2} )`$ 4 N Photon, Gluon, W, Z Antisymmetric Tensor $`( 1 , 0 ) \oplus ( 0 , 1 )`$ 6 N (Kalb-Ramond)<br>
Rarita-Schwinger $`( 1 , \tfrac{1}{2} ) , ( \tfrac{1}{2} , 1 )`$ 6 Y (Gravitino)<br>
Traceless Symmetric Tensor $`( 1 , 1 )`$ 9 Y (Graviton)


---

[← Recitation 6](35-recitation-6.md) · [Contents](00-contents.md) · [Recitation 8 →](37-recitation-8.md)
