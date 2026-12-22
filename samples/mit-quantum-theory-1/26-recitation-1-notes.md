[← Lecture 26 Notes](25-lecture-26-notes.md) · [Contents](00-contents.md) · [Recitation 2 Notes →](27-recitation-2-notes.md)

---

# Recitation 1 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/MIT8_321F17_Rec1.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-recitation-1-sep-15-2017"></a>Recitation 1 (Sep. 15, 2017)

<a id="01-1-1-simultaneous-diagonalization"></a>

## 1.1 Simultaneous Diagonalization

In the last lecture, we discussed the situations in which two operators can be simultaneously diagonalized. As we stated, two diagonalizable operators $`A`$ and $`B`$ are simultaneously diagonalizable if and only if they commute, $`[ A,B ] = 0`$. Note that this is equivalent to the statement that there exists a basis consisting of simultaneous eigenkets of both operators.

<!-- pdf2md:indent -->
Let’s go through the proof once again. Consider a basis $`\{| a_{i} \rangle \}`$ for which the diagonalizable operators $`A`$ and $`B`$ have

<a id="eq-1.1"></a>

```math
A | a_{i} \rangle = a_{i} | a_{i} \rangle , \quad B | a_{i} \rangle = b_{i} | a_{i} \rangle . \qquad \text{(1.1)}
```

This is a basis in which $`A`$ and $`B`$ are simultaneously diagonal; the $`| a_{i} \rangle`$ are eigenkets of both operators. Because the eigenvalues $`a_{i}`$ and $`b_{i}`$ are regular numbers in $`\mathbb{C}`$, they commute with one another and with the operators $`A`$ and $`B`$, so we find that

<a id="eq-1.2"></a>

```math
AB | a_{i} \rangle = a_{i} b_{i} | a_{i} \rangle = BA | a_{i} \rangle . \qquad \text{(1.2)}
```

The kets $`\{| a_{i} \rangle \}`$ form a basis, and so this shows that $`AB = BA`$, i.e., $`[ A,B, = ] 0`$. This proves the forward direction: if $`A`$ and $`B`$ are simultaneously diagonalizable, then they commute.

<!-- pdf2md:indent -->
Now consider two diagonalizable operators $`A`$ and $`B`$ that commute, $`AB = BA`$, and let $`\{| a_{i} \rangle \}`$ be a basis of eigenvectors of $`A`$,

<a id="eq-1.3"></a>

```math
A | a_{i} \rangle = a_{i} | a_{i} \rangle . \qquad \text{(1.3)}
```

This means that $`A`$ is diagonal in this basis. We can order the basis kets $`| a_{i} \rangle`$ so that eigenkets with the same eigenvalue are grouped together; in this case, $`A`$ corresponds to a matrix

<a id="eq-1.4"></a>

<!-- pdf2md:fix A = \begin{pmatrix} a_{1} & & & & & & \\ & \ddots & & & & & \\ & & a_{1} & & & & \\ & & & a_{2} & & & \\ & & & & \ddots & & \\ & & & & & a_{2} & \\ & & & & & & \ddots \end{pmatrix} . \qquad \text{(1.4)} -->

```math
A = \begin{pmatrix} a_{1} & & & & & & \\ & \ddots & & & & & \\ & & a_{1} & & & & \\ & & & a_{2} & & & \\ & & & & \ddots & & \\ & & & & & a_{2} & \\ & & & & & & \ddots \end{pmatrix} . \qquad \text{(1.4)}
```

Now, we see that in this basis

<a id="eq-1.5"></a>

```math
\begin{aligned} A ( B | a_{i} \rangle ) &= AB | a_{i} \rangle \\ &= BA | a_{i} \rangle \\ &= Ba_{i} | a_{i} \rangle \\ &= a_{i} ( B | a_{i} \rangle ) , \end{aligned} \qquad \text{(1.5)}
```

so $`B | a_{i} \rangle`$ is an eigenket of $`A`$ with eigenvalue $`a_{i}`$. This means that $`B | a_{i} \rangle`$ must be a superposition of the eigenkets of $`A`$ with eigenvalue $`a_{i}`$. Thus, $`B`$ is block diagonal in the basis $`\{| a_{i} \rangle \}`$. To see this, note that multiplying a matrix by a vector can be viewed as taking a linear combination of the matrix columns:

<a id="eq-1.6"></a>

<!-- pdf2md:fix \begin{pmatrix} | & | & & | \\ v_{1} & v_{2} & \dots & v_{n} \\ | & | & & | \end{pmatrix} \begin{pmatrix} c_{1} \\ c_{2} \\ \vdots \\ c_{n} \end{pmatrix} = c_{1} \begin{pmatrix} | \\ v_{1} \\ | \end{pmatrix} + c_{2} \begin{pmatrix} | \\ v_{2} \\ | \end{pmatrix} + \cdots + c_{n} \begin{pmatrix} | \\ v_{n} \\ | \end{pmatrix} \qquad \text{(1.6)} -->

```math
\begin{pmatrix} | & | & & | \\ v_{1} & v_{2} & \dots & v_{n} \\ | & | & & | \end{pmatrix} \begin{pmatrix} c_{1} \\ c_{2} \\ \vdots \\ c_{n} \end{pmatrix} = c_{1} \begin{pmatrix} | \\ v_{1} \\ | \end{pmatrix} + c_{2} \begin{pmatrix} | \\ v_{2} \\ | \end{pmatrix} + \cdots + c_{n} \begin{pmatrix} | \\ v_{n} \\ | \end{pmatrix} \qquad \text{(1.6)}
```

<div align="right"><a href="pdf/MIT8_321F17_Rec1.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/MIT8_321F17_Rec1.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup>

This is telling us that the matrix maps the first basis vector to the vector $`v_{1}`$, the second basis vector to the vector $`v_{2}`$, and so on. So, if $`B | a_{i} \rangle`$ is a superposition of kets with eigenvalue $`a_{i}`$, then the $`i`$th column of $`B`$ must only have nonzero entries in rows corresponding to kets with eigenvalues of $`a_{i}`$ under the action of $`A`$. Since we grouped the eigenvalues together, as seen in Eq. ([1.4](#eq-1.4)), this means that $`B`$ must consist of blocks,

<a id="eq-1.7"></a>

<!-- pdf2md:fix B = \begin{pmatrix} B_{1} & & \\ & B_{2} & \\ & & \ddots \end{pmatrix} , \qquad \text{(1.7)} -->

```math
B = \begin{pmatrix} B_{1} & & \\ & B_{2} & \\ & & \ddots \end{pmatrix} , \qquad \text{(1.7)}
```

where the $`B_{i}`$ are $`k_{i} \times k_{i}`$ blocks, with $`k_{i}`$ the number of occurrences of the eigenvalue $`a_{i}`$ on the diagonal of $`A`$. The block diagonal form of $`B`$ in this basis tells us that the eigenspaces of $`A`$ (subspaces spanned by the eigenkets with a particular eigenvalue) are invariant subspaces of the operator $`B`$, meaning that each eigenspace is mapped into itself under the action of $`B`$.

<!-- pdf2md:indent -->
We can then diagonalize $`B`$ by diagonalizing each of the blocks $`B_{i}`$. Diagonalizing the block $`B_{i}`$ only mixes eigenkets of $`A`$ with the same eigenvalue, so this process leaves $`A`$ diagonal. Thus, $`A`$ and $`B`$ are simultaneously diagonalizable. This proves the backward direction: if $`A`$ and $`B`$ commute, then they are simultaneously diagonalizable.

<a id="02-1-2-hilbert-spaces"></a>

## 1.2 Hilbert Spaces

Thus far in the course, we have been talking about bras and kets living in Hilbert spaces, but we have not carefully defined what a Hilbert space is. A _Hilbert space_ is a complete inner product space; more specifically, it is a real or complex inner product space that is complete with respect to the metric induced by the inner product.

<!-- pdf2md:indent -->
Let’s start piecing apart this definition. We have already discussed vector spaces and inner products. An _inner product space_ is simply a vector space $`V`$ over a field $`\mathbb{F}`$ (either $`\mathbb{R}`$ or $`\mathbb{C}`$) endowed with an inner product; that is, a map $`\langle \cdot , \cdot \rangle : V \times V \to \mathbb{F}`$ satisfying the following properties for all $`a,b \in \mathbb{F}`$ and $`u,v,w \in V`$:

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(a) </span>Linearity in the second argument:

<a id="eq-1.8"></a>

```math
\langle u,av + bw \rangle = a \langle u,v \rangle + b \langle u,w \rangle . \qquad \text{(1.8)}
```

</div>

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(b) </span>Conjugate symmetry:

<a id="eq-1.9"></a>

```math
\langle u,v \rangle = \langle v,u \rangle^{*} . \qquad \text{(1.9)}
```

</div>

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(c) </span>Positive-definiteness:

<a id="eq-1.10"></a>

```math
\langle v,v \rangle \geq 0 , \qquad \text{(1.10)}
```

and $`\langle v,v \rangle = 0`$ if and only if $`v =`$ **0**.

</div>

The inner product naturally induces a norm on $`V`$, given by

<a id="eq-1.11"></a>

```math
\| v \| = \sqrt{\langle v,v \rangle} \qquad \text{(1.11)}
```

for all $`v \in V`$. The properties of the inner product imply that this map is in fact a norm, i.e., a map $`\| \cdot \| : V \to \mathbb{F}`$ satisfying the following properties for all $`a \in \mathbb{F}`$ and $`u,v \in V`$:

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(a) </span>Absolute homogeneity:

<a id="eq-1.12"></a>

```math
\| av \| = | a | \| v \| . \qquad \text{(1.12)}
```

<div align="right"><a href="pdf/MIT8_321F17_Rec1.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/MIT8_321F17_Rec1.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup>

</div>

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(b) </span>Subadditivity (the triangle inequality):

<a id="eq-1.13"></a>

```math
\| u + v \| \leq \| u \| + \| v \| . \qquad \text{(1.13)}
```

</div>

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(c) </span>Definiteness: if $`\| v \| = 0`$, then $`v =`$ **0**.

</div>

This norm, in turn, induces a metric on $`V`$, given by

<a id="eq-1.14"></a>

```math
d ( u,v ) = \| u - v \| = \langle u - v,u - v \rangle \qquad \text{(1.14)}
```

for all $`u,v \in V`$. Once again, the properties of the inner product ensure that this map is a metric, i.e., a map $`d : V \times V \to \mathbb{F}`$ satisfying the following properties for all $`u,v,w \in V`$:

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(a) </span>Identity of indiscernables: $`d ( u,v ) = 0`$ if and only if $`u = v`$.

</div>

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(b) </span>Symmetry:

<a id="eq-1.15"></a>

```math
d ( u,v ) = d ( v,u ) . \qquad \text{(1.15)}
```

</div>

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(c) </span>Subadditivity (the triangle inequality):

<a id="eq-1.16"></a>

```math
d ( u,w ) \leq d ( u,v ) + d ( v,w ) . \qquad \text{(1.16)}
```

</div>

We said that a Hilbert space is a real or complex inner product space that is complete with respect to this induced metric, and so all that remains is to understand what completeness is. A metric space is _complete_ if all Cauchy sequences in the space converge to a point within the space. A _Cauchy sequence_ is a sequence $`\{ x_{n} \in V | n \in \mathbb{N} \}`$ whose elements become arbitrarily close to one another: for every real $`\epsilon > 0`$, there exists $`N \in \mathbb{N}`$ such that for all natural numbers $`m,n>N`$,

<a id="eq-1.17"></a>

```math
d ( x_{m} ,x_{n} ) <\epsilon . \qquad \text{(1.17)}
```

**1.2.1 Why do we care?**

Now we have the full picture of what a Hilbert space is: it is a vector space, endowed with an inner product, such that any sequence of points in the space that becomes arbitrarily close together as we progress through the sequence has a limit within the space. Why is this the mathematical structure we want? Why not simply work in an inner product space that may or may not be complete?

<!-- pdf2md:indent -->
From a practical or experimental standpoint, we don’t need the completeness condition. Any physical apparatus will only be able to distinguish a finite number of outcomes, and so this concept of convergence will not play a role in the experiments we can actually perform physically. However, completeness is crucial if we want to use the language we are familiar with in quantum mechanics.

<!-- pdf2md:indent -->
For example, the time evolution operator is defined as

<a id="eq-1.18"></a>

```math
\hat{U} ( t ) = e^{- i \hat{H} t/ \hbar} = \sum_{n = 0}^{\infty} \frac{( - i \hat{H} t/ \hbar )^{n}}{n !} . \qquad \text{(1.18)}
```

This operator is defined by its action on elements of the Hilbert space: for all $`| \psi \rangle \in \mathcal{H}`$, we have

<a id="eq-1.19"></a>

```math
\hat{U} ( t ) | \psi \rangle = \sum_{n = 0}^{\infty} \frac{( - it/ \hbar )^{n} \hat{H}^{n} | \psi \rangle}{n !} . \qquad \text{(1.19)}
```

<div align="right"><a href="pdf/MIT8_321F17_Rec1.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/MIT8_321F17_Rec1.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup>

By definition, this infinite sum is defined to be equal to the limit of the sequence of its partial sums. Thus, we can only make sense of this operator if this sequence of finite sums converges to some state within the Hilbert space!

<!-- pdf2md:indent -->
Another more formal issue is embedded in our use of the bra–ket notation. We use kets $`| \psi \rangle`$ to denote states in the Hilbert space $`\mathcal{H}`$ and bras $`\langle \phi |`$ to denote states in its continuous dual space $`\mathcal{H}^{*}`$. We regularly conflate two distinct notions: the inner product within the Hilbert space $`\mathcal{H}`$, and the action of linear functionals (bras) from the dual space on states in the Hilbert space. The reason we are allowed to do this is because every bra $`\langle \psi | \in \mathcal{H}^{*}`$ has a unique corresponding ket $`| \psi \rangle \in \mathcal{H}`$ such that the action of $`\langle \psi |`$ on any ket $`| \phi \rangle \in \mathcal{H}`$ is given by the inner product of $`| \psi \rangle`$ and $`| \phi \rangle`$:

<a id="eq-1.20"></a>

```math
\langle \psi | \phi \rangle = \langle | \psi \rangle , | \phi \rangle \rangle . \qquad \text{(1.20)}
```

This duality between bras and kets is guaranteed by the _Riesz representation theorem_, which only holds in Hilbert spaces.

<!-- pdf2md:indent -->
Heuristically, you can think of the reason we use Hilbert spaces in quantum mechanics analogously to why we use real numbers in physics. Any actual apparatus can only make measurements to some finite resolution, and so all physical measurements we will ever make will be rational numbers. However, when discussing the physics underlying these measurements, it is convenient to use the real numbers because they have many nice properties that the rational numbers do not.

<a id="03-1-3-hermitian-versus-self-adjoint-operators-and-the-spectral-theorem"></a>

## 1.3 Hermitian versus Self-Adjoint Operators and the Spectral Theorem

For this section, I will avoid using bras and kets within inner products because of notational clutter, and simply denote elements in the Hilbert space by $`u,v,\dots \in \mathcal{H}`$.

<!-- pdf2md:indent -->
In lecture, we talked about adjoint operators, and in particular discussed operators that are equal to their own adjoints, which we called Hermitian. We went on to discuss how Hermitian operators have a complete basis of orthonormal eigenvectors with real eigenvalues. In actuality, we have glossed over some technical details in this discussion.

<!-- pdf2md:indent -->
First, let’s define the notion of a bounded linear operator. A linear operator $`A`$ between normed spaces $`V`$ and $`W`$ is _bounded_ if there exists some $`M> 0`$ such that for all $`v \in V`$,

<a id="eq-1.21"></a>

```math
\| Av \|_{W} \leq M \| v \|_{V} . \qquad \text{(1.21)}
```

A linear operator is bounded if and only if it is continuous.

<!-- pdf2md:indent -->
Bounded linear operators work in the way we have discussed in class: if $`A`$ is a bounded linear operator acting in a Hilbert space $`\mathcal{H}`$, then there exists a unique bounded linear operator $`A^{\dagger}`$, called the _adjoint_ of $`A`$, that satisfies

<a id="eq-1.22"></a>

```math
\left\langle A^{\dagger} u,v \right\rangle = \langle u,Av \rangle \qquad \text{(1.22)}
```

for all $`u,v \in \mathcal{H}`$. The operator $`A`$ is self-adjoint if $`A^{\dagger} = A`$. Note that all linear operators on a finite-dimensional normed space are bounded.

<!-- pdf2md:indent -->
The complications arise when we consider unbounded operators. Note that many of the operators we commonly talk about in quantum mechanics are unbounded: momentum, position, and the Hamiltonians of many systems, to name a few. An unbounded operator (this should be thought of as “not necessarily bounded”) $`A`$ : $`X \to Y`$ is a linear map from a linear subspace dom$`( A ) \subseteq X`$ to the space $`Y`$. The subset dom$`( A )`$ is called the domain of $`A`$. Two unbounded operators are equal if they have the same domain and agree on that domain.

<!-- pdf2md:indent -->
Now consider an unbounded operator $`A`$: dom$`( A ) \subseteq \mathcal{H} \to \mathcal{H}`$ acting in a Hilbert space $`\mathcal{H}`$. The operator $`A`$ is _Hermitian_ (or _symmetric_, if you’re a mathematician) if it satisfies

<a id="eq-1.23"></a>

```math
\langle Au,v \rangle = \langle u,Av \rangle \qquad \text{(1.23)}
```

<div align="right"><a href="pdf/MIT8_321F17_Rec1.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/MIT8_321F17_Rec1.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup>

for all $`u,v \in`$ dom$`( A )`$. This appears similar to the definition of a Hermitian operator we gave in class, but note that this relation only has to hold for elements in the domain of $`A`$ (indeed, it wouldn’t make sense otherwise). The _Hellinger–Toeplitz theorem_ states that any Hermitian operator $`A`$ with dom$`( A ) = \mathcal{H}`$ is necessarily bounded. Thus, all of the unbounded operators we discuss in physics, such as the momentum operator, cannot be defined as Hermitian operators on the entire Hilbert space!

<!-- pdf2md:indent -->
Crucially, the spectral theorem only applies to self-adjoint operators, and not to Hermitian ones (contrary to what we stated in the lecture). So next, we must understand what a self-adjoint operator is, and to do so, we must understand adjoint operators of unbounded linear operators. For a densely-defined unbounded linear operator $`A`$ acting in a Hilbert space $`\mathcal{H}`$, we define the adjoint $`A^{\dagger}`$ of $`A`$ as follows. The domain of $`A^{\dagger}`$ is the set of vectors $`u \in \mathcal{H}`$ such that

<a id="eq-1.24"></a>

```math
v \mapsto \langle u,Av \rangle \qquad \text{(1.24)}
```

is a continuous linear functional for all $`v \in`$ dom$`( A )`$. For each such $`u`$, this linear functional can be extended using linearity and the density of the domain to a unique continuous linear functional on all of $`\mathcal{H}`$ (see the Hahn–Banach theorem). Then, using the Riesz representation theorem, if $`u \in`$ dom $`\left( A^{\dagger} \right)`$, then there exists a unique $`w \in \mathcal{H}`$ such that

<a id="eq-1.25"></a>

```math
\langle u,Av \rangle = \langle w,v \rangle \qquad \text{(1.25)}
```

for all $`v \in`$ dom$`( A )`$. We then define $`A^{\dagger} u : = w`$. Note that $`A`$ had to be densely-defined in order for its adjoint to be well-defined.

<!-- pdf2md:indent -->
We can now define symmetric and self-adjoint operators in terms of their adjoint operators. An operator $`A`$ is symmetric if dom$`( A ) \subseteq`$ dom $`\left( A^{\dagger} \right)`$ and $`A^{\dagger}`$ agrees with $`A`$ when restricted to dom$`( A )`$. An operator $`A`$ is self-adjoint if dom$`( A )`$ = dom $`\left( A^{\dagger} \right)`$ and both operators agree on this domain.

<!-- pdf2md:indent -->
The spectral theorem, as stated in class, said that every Hermitian operator has an orthonormal basis of eigenkets with real eigenvalues. In actuality, this theorem only applies to self-adjoint operators. The formal way to state the spectral theorem for unbounded operators on infinitedimensional spaces is to say that a densely-defined self-adjoint operator $`A`$ is _unitarily equivalent_ to a multiplication operator. This means that there is a unitary transformation $`U`$: $`\mathcal{H} \to \mathcal{H}`$ and a multiplication operator $`M`$ such that $`U`$ is a bijection between dom$`( A )`$ and dom$`( M )`$ and

<a id="eq-1.26"></a>

```math
U^{- 1} MUv = Av \qquad \text{(1.26)}
```

for all $`v \in`$ dom$`( A )`$. Rather formally, a _multiplication operator_ $`M`$ is an operator acting on measurable functions $`g ( x )`$ on a measure space $`( X, \Sigma ,\mu )`$ for which there exists a real-valued measurable function $`f`$ on $`X`$ such that

<a id="eq-1.27"></a>

```math
( Mg ) ( x ) = f ( x ) g ( x ) \qquad \text{(1.27)}
```

for all functions $`g`$ such that $`f ( x ) g ( x )`$ is square-integrable. This more formal definition is useful because it allows us to use the spectral theorem in cases where there is a continuous spectrum.

<!-- pdf2md:indent -->
What if the operators we want to consider are not self-adjoint? A similar concept is that of an _essentially_ self-adjoint operator, which is heuristically “good enough” that we can treat it like it’s self-adjoint. An operator is _essentially self-adjoint_ if its closure is self-adjoint. The closure of an operator is defined as follows: consider the _graph_ of the operator $`A`$, given by

<a id="eq-1.28"></a>

```math
\Gamma ( A ) = \{ ( u,v ) \in \mathcal{H} \oplus \mathcal{H} | v = Au \} . \qquad \text{(1.28)}
```

If the topological closure of $`\Gamma ( A )`$ in $`\mathcal{H} \oplus \mathcal{H}`$ also happens to be the graph of some operator, then this operator is called the _closure_ of $`A`$. If an operator has a closure, it is called _closable_ (note that<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/MIT8_321F17_Rec1.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p6" href="pdf/MIT8_321F17_Rec1.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup></span> every Hermitian operator is closable). An operator is essentially self-adjoint if and only if it has a unique self-adjoint extension, which is its closure.

<!-- pdf2md:indent -->
Finally, let’s look at an example from physics to see where this actually comes into play. Consider the one-dimensional momentum operator,

<a id="eq-1.29"></a>

```math
\hat{p} = - i \hbar \frac{d}{d x} , \qquad \text{(1.29)}
```

on the Hilbert space $`L^{2} (`$ [$`0 ,`$ 1]) of square-integrable functions on the interval [0$`,`$ 1]. In order to define this operator on this space of functions, we must specify boundary conditions to specify its domain. Consider the choice

<a id="eq-1.30"></a>

```math
\text{ dom } ( \hat{p} ) = \{ f \in C^{\infty} ( [ 0 , 1 ] ) | f ( 0 ) = f ( 1 ) = 0 \} , \qquad \text{(1.30)}
```

the set of smooth functions on [0$`, 1`$] that vanish at the endpoints. Using integration by parts, we see that the momentum operator is Hermitian on this domain:

<a id="eq-1.31"></a>

```math
\begin{aligned}
\langle f, \hat{p}g \rangle &= \int_0^1 dx \ f^*(x) \left( -i\hbar \frac{dg}{dx} \right) \\ 
&= -\int_0^1 dx \left( -i\hbar \frac{df^*(x)}{dx} \right) g(x) \\ 
&= \int_0^1 dx \left( -i\hbar \frac{df(x)}{dx} \right)^* g(x) \\ 
&= \langle \hat{p}f, g \rangle.
\end{aligned} \qquad \text{(1.31)}
```

<!-- pdf2md:indent -->
However, this operator is not essentially self-adjoint on this domain. The closure of $`\hat{p}`$ has domain

<a id="eq-1.32"></a>

```math
\text{ dom } \left( \hat{p}^{\text{ cl }} \right) = \{ \text{ twice } - \text{ differentiable functions } f \in L^{2} ( [ 0 , 1 ] ) | f ( 0 ) = f ( 1 ) = 0 \} , \qquad \text{(1.32)}
```

while the adjoint of $`\hat{p}`$ has the larger domain

<a id="eq-1.33"></a>

```math
\text{ dom } \left( \hat{p}^{\dagger} \right) = \{ \text{ twice } - \text{ differentiable functions } f \in L^{2} ( [ 0 , 1 ] ) \} . \qquad \text{(1.33)}
```

Note that the domain of the adjoint of the closure of an operator is equal to the domain of the adjoint, and so this is sufficient to show that $`\hat{p}`$ is not essentially self-adjoint. The domain of the adjoint has no boundary conditions, because the boundary conditions on the domain of $`A`$ were sufficient for $`\hat{p}`$ to be Hermitian with no constraints on the domain of the adjoint.

<!-- pdf2md:indent -->
A better choice of boundary conditions sets the domain of $`\hat{p}`$ as

<a id="eq-1.34"></a>

```math
\text{ dom } ( \hat{p} ) = \{ f \in C^{\infty} ( [ 0 , 1 ] ) | f ( 0 ) = f ( 1 ) \} , \qquad \text{(1.34)}
```

in which case $`\hat{p}`$ is essentially self-adjoint, meaning that we can identify a unique self-adjoint extension of $`\hat{p}`$ and apply the spectral theorem to that extension. You already know the corresponding physics statement: on the second domain, with periodic boundary conditions, there is an orthonormal basis of eigenfunctions of $`\hat{p}`$, given by

<a id="eq-1.35"></a>

```math
f_{n} ( x ) = e^{2 \pi inx/ \hbar} , \qquad \text{(1.35)}
```

while on the original domain the momentum operator has no eigenfunctions.


---

[← Lecture 26 Notes](25-lecture-26-notes.md) · [Contents](00-contents.md) · [Recitation 2 Notes →](27-recitation-2-notes.md)
