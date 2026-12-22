[← Lecture 19 Notes](18-lecture-19-notes.md) · [Contents](00-contents.md) · [Lecture 21 Notes →](20-lecture-21-notes.md)

---

# Lecture 20 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p87" href="pdf/MIT8_321F17_lec20.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 87]</sup></a> <sup>Lecture 20 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-20-nov-20-2017"></a>Lecture 20 (Nov. 20, 2017)

<a id="01-20-1-matrix-elements-of-angular-momentum-operators"></a>

## 20.1 Matrix Elements of Angular Momentum Operators

Assume that we have normalized $`| j,m \rangle`$. By definition, since these are eigenstates of $`\boldsymbol{J}^{2}`$ and $`J_{z}`$, these operators are diagonal, with

<a id="eq-20.1"></a>

```math
\begin{aligned} \langle j^{\prime} ,m^{\prime} | \boldsymbol{J}^{2} | j,m \rangle &= j ( j + 1 ) \hbar^{2} \delta_{jj^{\prime}} \delta_{mm^{\prime}} , \\ \langle j^{\prime} ,m^{\prime} | J_{z} | j,m \rangle &= m \hbar \delta_{jj^{\prime}} \delta_{mm^{\prime}} . \end{aligned} \qquad \text{(20.1)}
```

<!-- pdf2md:indent -->
Now we only need to compute the matrix elements of $`J_{x}`$ and $`J_{y}`$. We will make use of the identity

<a id="eq-20.2"></a>

```math
\langle j,m | J_{+} J_{-} | j,m \rangle = \langle j,m | \boldsymbol{J}^{2} - J_{z}^{2} - \hbar J_{z} | jm \rangle = \hbar^{2} \left( j ( j + 1 ) - m^{2} - m \right) . \qquad \text{(20.2)}
```

We also know that

<a id="eq-20.3"></a>

```math
J_{+} | j,m \rangle = c_{j,m}^{( + )} | j,m + 1 \rangle . \qquad \text{(20.3)}
```

We still need to determine the coefficient $`c_{j,m}^{( + )}`$. Using ([20.2](#eq-20.2)) and $`J_{-} = J_{+}^{\dagger}`$, we see that

<a id="eq-20.4"></a>

```math
\left| c_{j,m}^{( + )} \right|^{2} = \hbar^{2} ( j ( j + 1 ) - m ( m + 1 ) ) = \hbar^{2} ( j - m ) ( j + m + 1 ) . \qquad \text{(20.4)}
```

We will choose (by convention) for $`c_{j,m}^{( + )}`$ to be real and positive, which then gives us

<a id="eq-20.5"></a>

```math
J_{+} | j,m \rangle = \hbar \sqrt{( j - m ) ( j + m + 1 )} | j,m + 1 \rangle . \qquad \text{(20.5)}
```

A similar argument gives us

<a id="eq-20.6"></a>

```math
J_{-} | j,m \rangle = \hbar \sqrt{( j + m ) ( j - m + 1 )} | j,m - 1 \rangle . \qquad \text{(20.6)}
```

Packaging these results together, we have

<a id="eq-20.7"></a>

```math
\langle j^{\prime} ,m^{\prime} | J_{\pm} | j,m \rangle = \hbar \sqrt{( j \mp m ) ( j \pm m + 1 )} \delta_{jj^{\prime}} \delta_{m^{\prime} ,m \pm 1} . \qquad \text{(20.7)}
```

We see that when $`m = + j`$, the state is annihilated by $`J_{+}`$, and when $`m = - j`$, the state is annihilated by $`J_{-}`$, exactly as required.

<!-- pdf2md:indent -->
We can now easily calculate the matrix elements of $`J_{x}`$ and $`J_{y}`$, as they are linear combinations of $`J_{\pm}`$. This allows us to explicitly write matrix representations of $`\boldsymbol{J}`$ for fixed $`j`$. As an example, consider $`j = 1`$. In this case,

<a id="eq-20.8"></a>

```math
J_{z} = \hbar \begin{pmatrix} 1 & 0 & 0 \\ 0 & 0 & 0 \\ 0 & 0 & - 1 \end{pmatrix} , \qquad \text{(20.8)}
```

where the basis is ordered as $`m = + 1 , 0 , - 1`$. Using the matrix elements for $`J_{\pm}`$, we can write down

<a id="eq-20.9"></a>

```math
\begin{aligned}
J_x &= \frac{J_+ + J_-}{2} = \frac{\hbar}{2} \begin{pmatrix} 0 & \sqrt{2} & 0 \\ \sqrt{2} & 0 & \sqrt{2} \\ 0 & \sqrt{2} & 0 \end{pmatrix}, \\ 
J_y &= \frac{J_x - J_y}{2i} = \frac{\hbar}{2} \begin{pmatrix} 0 & -\sqrt{2}i & 0 \\ \sqrt{2}i & 0 & -\sqrt{2}i \\ 0 & \sqrt{2}i & 0 \end{pmatrix}.
\end{aligned} \qquad \text{(20.9)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec20.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 87]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p88" href="pdf/MIT8_321F17_lec20.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 88]</sup></a> <sup>Lecture 20 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
For any fixed $`j`$, we can now also construct matrix elements of the finite rotation operator $`\mathcal{D} ( R )`$. For a fixed $`j`$, the angular momentum operators are (2$`j + 1 ) \times ( 2 j + 1`$) Hermitian matrices, and so the rotation matrix $`\mathcal{D} ( R )`$ will be (2$`j + 1 ) \times ( 2 j + 1`$) unitary matrices. Consider a rotation by angle $`\theta`$ about the axis $`\hat{\boldsymbol{n}}`$ . First, we construct an infinitesimal rotation by $`\delta \theta`$ about the axis $`\hat{\boldsymbol{n}}`$ :

<a id="eq-20.10"></a>

<!-- pdf2md:fix \mathcal{D} ( R_{\delta \theta} ) = 1 - \frac{i}{\hbar} ( \boldsymbol{J} \cdot \hat{\boldsymbol{n}} ) \delta \theta + O \left( \delta \theta^{2} \right) . \qquad \text{(20.10)} -->

```math
\mathcal{D} ( R_{\delta \theta} ) = 1 - \frac{i}{\hbar} ( \boldsymbol{J} \cdot \hat{\boldsymbol{n}} ) \delta \theta + \mathcal{O} \left( \delta \theta^{2} \right) . \qquad \text{(20.10)}
```
<!-- mdBun:improved by="Claude" -->

We can then build up a finite rotation by multiplying infinitesimal rotations $`N`$ times and taking $`N \to \infty`$,

<a id="eq-20.11"></a>

```math
\begin{aligned} \mathcal{D} ( R ( \theta , \hat{\boldsymbol{n}} ) ) &= \lim_{N \to \infty} ( \mathcal{D} ( \theta /N, \hat{\boldsymbol{n}} ) )^{N} \\ &= \lim_{N \to \infty} \left( 1 - \frac{i}{\hbar} ( \boldsymbol{J} \cdot \hat{\boldsymbol{n}} ) \frac{\theta}{N} + O \left( ( \theta /N )^{2} \right) \right)^{N} \\ &= e^{- i\theta \boldsymbol{J} \cdot \hat{\boldsymbol{n}} / \hbar} . \end{aligned} \qquad \text{(20.11)}
```

<a id="02-20-2-rotation-groups"></a>

## 20.2 Rotation Groups

In general, symmetry operations form a mathematical structure called a _group_.

<a id="definition-1"></a>**Definition 1.** A set $`\{ g_{i} \} : = G`$ forms a group if there exists a multiplication operation $`\cdot`$ such that:

```math
\bullet \text{ for all } g_{1} ,g_{2} \in G , g_{1} \cdot g_{2} \in G ;
```

<!-- pdf2md:indent -->
$`\bullet`$ multiplication is associative: for all $`g_{1} ,g_{2} ,g_{3} \in G`$,

<a id="eq-20.12"></a>

```math
( g_{1} \cdot g_{2} ) \cdot g_{3} = g_{1} \cdot ( g_{2} \cdot g_{3} ) ; \qquad \text{(20.12)}
```

<!-- pdf2md:indent -->
$`\bullet`$ there exists 1 $`\in G`$ such that

<a id="eq-20.13"></a>

```math
1 \cdot g = g \cdot 1 = g ; \qquad \text{(20.13)}
```

<!-- pdf2md:indent -->
$`\bullet`$ for every $`g \in G`$, there exists $`g^{- 1} \in G`$ such that

<a id="eq-20.14"></a>

```math
g \cdot g^{- 1} = g^{- 1} \cdot g = 1 . \qquad \text{(20.14)}
```

<!-- pdf2md:indent -->
For example, the set of $`3 \times 3`$ orthogonal matrices forms a group under the operation of matrix multiplication. This group is known as the _orthogonal group_ O(3). If we restrict our attention to rotations with $`\det R`$ = +1, then we get a subgroup (a subset that is itself also a group under matrix multiplication) called the _special orthogonal group_ SO(3).

<!-- pdf2md:indent -->
There is another pertinent group to the discussion of rotations, which is the group of $`2 \times 2`$ unitary matrices satisfying $`\det U = 1`$. Any matrix of this kind can be written in the form

<a id="eq-20.15"></a>

```math
U ( a,b ) = \begin{pmatrix} a & b \\ - b^{*} & a^{*} \end{pmatrix} , \qquad \text{(20.15)}
```

with $`| a |^{2} + | b |^{2} = 1`$. Such matrices form a group under matrix multiplication, known as the _special unitary group_ SU(2).

<!-- pdf2md:indent -->
In quantum mechanics, rotations are represented by unitary operators $`\mathcal{D} ( R )`$. These unitary operators must themselves form a group, because the product of two of these operators must give another, the composition is associative, there is an identity operation, and $`\mathcal{D} \left( R^{- 1} \right)`$ is the inverse of $`\mathcal{D} ( R )`$. In particular, we can see that the $`\mathcal{D} ( R )`$ must satisfy the same group identities as the group of rotations $`R`$.

<div align="right"><a href="pdf/MIT8_321F17_lec20.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 88]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p89" href="pdf/MIT8_321F17_lec20.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 89]</sup></a> <sup>Lecture 20 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
The matrix elements of $`\mathcal{D} ( R )`$ are

<a id="eq-20.16"></a>

```math
\mathcal{D}_{m^{\prime} ,m}^{( j )} ( R ) = \langle j,m^{\prime} | e^{- i\theta \boldsymbol{J} \cdot \hat{\boldsymbol{n}} / \hbar} | j,m \rangle . \qquad \text{(20.16)}
```

Note that we have chosen the same $`j`$ for both the bra and ket; this is because $`\mathcal{D} ( R )`$ commutes with $`\boldsymbol{J}^{2}`$, so a rotation cannot change the value of $`\boldsymbol{J}^{2}`$. As a result, in the full ket space, the (infinitedimensional) matrix for $`\mathcal{D} ( R )`$ is block diagonal in the $`( j,m )`$ basis, where each block corresponds to one value of $`j`$. The block corresponding to $`j`$ will be a (2$`j + 1 ) \times ( 2 j + 1`$) submatrix.

<!-- pdf2md:indent -->
An explicit set of matrices that satisfies the same group identities as a group is called a _(linear) group representation_. Thus, the $`\mathcal{D} ( R )`$ form a representation of SO(3). In particular, this representation is called a _completely reducible_ representation, because it can be written in block diagonal form. Each block on the diagonal of $`\mathcal{D} ( R )`$, taken as a standalone matrix $`\mathcal{D}_{m^{\prime} ,m}^{( j )}`$ for fixed $`j`$, is an _irreducible_ representation (sometimes referred to as an _irrep_), as it has no invariant subspaces.

<!-- pdf2md:indent -->
Consider $`j = 1 / 2`$. In this case, $`m`$ and $`m^{\prime}`$ take on the values $`\pm \tfrac{1}{2}`$. The rotation operator matrix elements are

<a id="eq-20.17"></a>

```math
\mathcal{D}_{m^{\prime} ,m}^{( 1 / 2 )} ( \theta , \hat{\boldsymbol{n}} ) = \langle m^{\prime} | e^{- i\theta \boldsymbol{\sigma} \cdot \hat{\boldsymbol{n}} / 2} | m \rangle . \qquad \text{(20.17)}
```

That is, the rotation operators are

<a id="eq-20.18"></a>

```math
\begin{aligned} \mathcal{D}^{( 1 / 2 )} ( \theta , \hat{\boldsymbol{n}} ) &= e^{- i\theta \boldsymbol{\sigma} \cdot \hat{\boldsymbol{n}} / 2} \\ &= \cos \frac{\theta}{2} - i ( \boldsymbol{\sigma} \cdot \hat{\boldsymbol{n}} ) \sin \frac{\theta}{2} . \end{aligned} \qquad \text{(20.18)}
```

Explicitly,

<a id="eq-20.19"></a>

```math
\mathcal{D}^{( 1 / 2 )} ( \theta , \hat{\boldsymbol{n}} ) = \begin{pmatrix} \cos \tfrac{\theta}{2} - in_{z} \sin \tfrac{\theta}{2} & ( - in_{x} - n_{y} ) \sin \tfrac{\theta}{2} \\ ( - in_{x} + n_{y} ) \sin \tfrac{\theta}{2} & \cos \tfrac{\theta}{2} + in_{z} \sin \tfrac{\theta}{2} \end{pmatrix} . \qquad \text{(20.19)}
```

This may seem unusual, because this is an SU(2) matrix. The operators $`\mathcal{D}^{( 1 / 2 )} ( \theta , \hat{\boldsymbol{n}} )`$ form a representation of SU(2), even though we originally set out to find a representation of SO(3).

<!-- pdf2md:indent -->
Rotations of 3D space can be characterized either by an SO(3) matrix $`R`$ (a three-dimensional irrep) or by an SU(2) matrix $`U`$ (a two-dimensional irrep). But SO(3) and SU(2) are not in one-toone correspondence. Suppose we consider a rotation by $`\theta = 2 \pi`$ along some axis $`\hat{\boldsymbol{n}}`$ . For SO(3),

<a id="eq-20.20"></a>

```math
R ( 2 \pi , \hat{\boldsymbol{n}} ) = 𝟙_{3} , \qquad \text{(20.20)}
```

while for SU(2),

<a id="eq-20.21"></a>

```math
\mathcal{D}^{( 1 / 2 )} ( 2 \pi , \hat{\boldsymbol{n}} ) = e^{- i\pi \boldsymbol{\sigma} \cdot \hat{\boldsymbol{n}}} = - 𝟙_{2} . \qquad \text{(20.21)}
```

The result is that for any spin-$`\frac{1}{2}`$ system, the phase of the wavefunction is rotated by $`\pi`$ under a physical 2$`\pi`$ rotation.


---

[← Lecture 19 Notes](18-lecture-19-notes.md) · [Contents](00-contents.md) · [Lecture 21 Notes →](20-lecture-21-notes.md)
