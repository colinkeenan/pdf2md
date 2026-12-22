[← Syllabus](01-syllabus.md) · [Contents](00-contents.md) · [Lecture 2 Notes →](03-lecture-2-notes.md)

---

# Lecture 1 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/MIT8_321F17_lec1.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-1-sep-6-2017"></a>Lecture 1 (Sep. 6, 2017)

<a id="01-1-1-a-weird-example-in-quantum-mechanics"></a>

## 1.1 A “Weird” Example in Quantum Mechanics

Suppose we have an atom with spin-$`\frac{1}{2}`$, and we measure the $`z`$-component of its spin, $`S^{z}`$. The first claim of quantum mechanics that differs from classical mechanics is that we will always find one of the two values, $`\pm \tfrac{\hbar}{2}`$, where $`\hbar = \tfrac{h}{2 \pi}`$.

<!-- pdf2md:indent -->
The first thing we should wonder is, “How can we reasonably make this measurement?” There is a standard setup for such a measurement known as the Stern–Gerloch filter. We shoot a beam of these atoms through a region of spatially-varying magnetic field $`\boldsymbol{B} = B ( z ) \hat{\boldsymbol{z}}`$, such as the region between a square north-pole magnet and a pointed south-pole magnet. When travelling through this region, spin-up and spin-down particles will deflect in opposite directions, allowing us to filter the particles by their spin.

<!-- pdf2md:indent -->
The reason this works is that the energy of the magnetic dipole moment of the atom in the magnetic field is

<a id="eq-1.1"></a>

```math
E = - \boldsymbol{\mu} \cdot \boldsymbol{B} = - \mu_{z} B_{z} , \qquad \text{(1.1)}
```

and the force on the atom in the $`z`$-direction is thus

<a id="eq-1.2"></a>

```math
F_{z} = - \frac{\partial E}{\partial z} = \mu_{z} \frac{d B_{z}}{d z} . \qquad \text{(1.2)}
```

Thus, states with different values of $`\mu_{z}`$ will deflect in different directions along the $`z`$-axis.

<!-- pdf2md:indent -->
Now, let’s imagine we have such an apparatus that can filter out the components of spin. We could modify this apparatus by changing its axis of orientation, and in this way we could create filters for spin along each of the $`x - , y`$-, and $`z`$-axes. Imagine then a sequence of filtering protocols to which we can subject our beam of atoms.

<!-- pdf2md:indent -->
First, suppose we use this device to select out the $`S^{z} = + \tfrac{\hbar}{2}`$ atoms, and then measure $`S^{z}`$ once again. This can be done by feeding the spin-up output of one $`z`$-oriented Stern–Gerloch filter into the input of a second $`z`$-oriented Stern–Gerloch filter. With this setup, we will find that 100% of the output of the second Stern–Gerloch filter will be spin-up.

<!-- pdf2md:indent -->
Now consider altering this setup so that the second filter is oriented along the $`x`$-axis, so we are sending the atoms through a $`z`$-axis filter and then an $`x`$-axis filter. The claim in quantum mechanics is that we will now find that $`S^{x} = + \tfrac{\hbar}{2}`$ 50% of the time, and $`S^{x} = - \tfrac{\hbar}{2}`$ 50% of the time.

<!-- pdf2md:indent -->
Now let’s complicate matters further by taking the $`S^{x} = + \tfrac{\hbar}{2}`$ output of the $`x`$-axis filter and feeding it into yet another $`z`$-axis filter. The claim is that we will find $`S^{z} = + \tfrac{\hbar}{2}`$ 50% of the time, and $`S^{z} = - \tfrac{\hbar}{2}`$ 50% of the time. We have filtered out atoms that are only spin-up along the $`z`$-axis, then from among these we have filtered out only those that are spin-up along the $`x`$-axis, and then measured the spin along the $`z`$-axis again, and found that the atoms are equally likely to be spin-up and spin-down along the $`z`$-axis.

<!-- pdf2md:indent -->
The reason for this phenomenon is that in quantum mechanics, $`S^{z}`$ and $`S^{x}`$ are _incompatible observables_, and cannot be measured simultaneously with complete accuracy. As far as we know, this behavior is inconsistent with a classical description of the state of a spin-$`\frac{1}{2}`$ particle.

<a id="02-1-2-the-fundamental-postulates-of-quantum-mechanics"></a>

## 1.2 The Fundamental Postulates of Quantum Mechanics

We will take the following as postulates of a quantum mechanical system:

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">1. </span>The state of a quantum mechanical system at a fixed time $`t`$ is given by a mathematical object known as a _vector_ (or more precisely, a _ray_) $`| \psi \rangle`$, which is an element of a _complex Hilbert space_ $`\mathcal{H}`$.

<div align="right"><a href="pdf/MIT8_321F17_lec1.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/MIT8_321F17_lec1.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup>

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">2. </span>Observers cannot measure the state directly, but rather can only measure _observables_, which are _Hermitian operators_ that act in the Hilbert space $`\mathcal{H}`$, and whose eigenvectors form a complete set.

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">3. </span>A measurement of an observable $`\hat{A}`$ returns one of its eigenvalues.

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">a. </span>If $`\hat{A}`$ is measured in a state $`| \psi \rangle`$, then the probability that $`A = a`$ is given by

<a id="eq-1.3"></a>

```math
\langle \psi | M_{a} | \psi \rangle , \qquad \text{(1.3)}
```

```math
\text{ where }
```

<a id="eq-1.4"></a>

```math
M_{a} = \sum_{j : a_{j} = a} | a_{j} \rangle \langle a_{j} | \qquad \text{(1.4)}
```

is the _measurement operator_. Here, the sum is over all states $`| a_{j} \rangle`$ with eigenvalue $`a`$, i.e., $`\hat{A} | a_{j} \rangle = a | a_{j} \rangle`$.

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">b. </span>After measurement, the system is in the state

<a id="eq-1.5"></a>

```math
| \tilde{\psi} \rangle \propto M_{a} | \psi \rangle . \qquad \text{(1.5)}
```

This is an often-discussed feature of quantum mechanics, referred to as the “collapse” of the wavefunction.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">4. </span>Time evolution is carried out by a map

<a id="eq-1.6"></a>

```math
| \psi ( t ) \rangle \mapsto | \psi \left( t^{\prime} \right) \rangle = U ( t^{\prime} ,t ) | \psi ( t ) \rangle , \qquad \text{(1.6)}
```

where $`U ( t^{\prime} ,t )`$ is the _time-evolution operator_, which is a _unitary operator_, $`U^{\dagger} U = 𝟙`$. The infinitesimal form of the time-evolution operator, when $`t^{\prime}`$ and $`t`$ are infinitesimally separated, takes the form

<a id="eq-1.7"></a>

```math
i \hbar \frac{d}{d t} | \psi ( t ) \rangle = \hat{H} | \psi ( t ) \rangle , \qquad \text{(1.7)}
```

where $`\hat{H}`$ is a Hermitian operator called the _Hamiltonian_.

</div>

<a id="03-1-3-mathematical-preliminaries"></a>

## 1.3 Mathematical Preliminaries

**1.3.1 Hilbert Spaces**

We will begin by recalling the definition of a vector space. A _vector space_ $`V`$ is a collection of objects $`\{| \alpha \rangle \}`$ with several properties:

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>There is a well-defined _addition_ operator ‘+’ defined on this collection, so that for any $`| \alpha \rangle , | \beta \rangle \in V`$, there exists a unique state

<a id="eq-1.8"></a>

```math
| \alpha \rangle + | \beta \rangle : = | \gamma \rangle \in V. \qquad \text{(1.8)}
```

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">a. </span>We demand that the addition operator is _commutative_: for all $`| \alpha \rangle , | \beta \rangle \in V`$,

<a id="eq-1.9"></a>

```math
| \alpha \rangle + | \beta \rangle = | \beta \rangle + | \alpha \rangle . \qquad \text{(1.9)}
```

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">b. </span>We demand that the addition operator is _associative_: for all $`| \alpha \rangle , | \beta \rangle , | \gamma \rangle \in V`$,

<a id="eq-1.10"></a>

```math
( | \alpha \rangle + | \beta \rangle ) + | \gamma \rangle = | \alpha \rangle + ( | \beta \rangle + | \gamma \rangle ) . \qquad \text{(1.10)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec1.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/MIT8_321F17_lec1.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup>

</div>

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>We require the existence of a _null vector_ $`| 0 \rangle \in V`$ with the property that

<a id="eq-1.11"></a>

```math
| 0 \rangle + | \alpha \rangle = | \alpha \rangle \qquad \text{(1.11)}
```

for all $`| \alpha \rangle \in V`$.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>For all $`| \alpha \rangle \in V`$, we require the existence of an _inverse_ state $`-| \alpha \rangle \in V`$ with the property

<a id="eq-1.12"></a>

```math
| \alpha \rangle + ( -| \alpha \rangle ) = | 0 \rangle . \qquad \text{(1.12)}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">4. </span>There is a well-defined _scalar multiplication_ operation: for some field $`\mathbb{F}`$ (such as $`\mathbb{R}`$ or $`\mathbb{C}`$), we can multiply any state $`| \alpha \rangle \in V`$ by any _scalar_ $`c \in \mathbb{F}`$, yielding a unique state $`c | \alpha \rangle \in V`$.

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">a. </span>For all $`c,d \in \mathbb{F}`$ and $`| \alpha \rangle \in V`$, scalar multiplication must satisfy

<a id="eq-1.13"></a>

```math
c ( d | \alpha \rangle ) = ( cd ) | \alpha \rangle , \qquad \text{(1.13)}
```

where $`cd`$ indicates multiplication in the field $`\mathbb{F}`$.

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">b. </span>For all $`| \alpha \rangle \in V`$, the multiplicative identity element 1 $`\in \mathbb{F}`$ must satisfy

<a id="eq-1.14"></a>

```math
1 | \alpha \rangle = | \alpha \rangle . \qquad \text{(1.14)}
```

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">c. </span>Scalar multiplication must distribute over addition in the vector space: for all $`c \in \mathbb{F}`$ and

<a id="eq-1.15"></a>

```math
\begin{aligned} & \quad | \alpha \rangle , | \beta \rangle \in V , \text{ we must have } \\ c ( | \alpha \rangle + | \beta \rangle ) &= c | \alpha \rangle + c | \beta \rangle \end{aligned} \qquad \text{(1.15)}
```

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">d. </span>Scalar multiplication must distribute over addition in the field of scalars: for all $`c,d \in F`$ and $`| \alpha \rangle \in V`$, we must have

<a id="eq-1.16"></a>

```math
( c + d ) | \alpha \rangle = c | \alpha \rangle + d | \alpha \rangle . \qquad \text{(1.16)}
```

</div>

</div>

If the field of scalars is $`\mathbb{F}`$, then we refer to $`V`$ as a “vector space over $`\mathbb{F}`$.” A vector space $`V`$ is called a _real vector space_ if its field of scalars is the field of real numbers, $`\mathbb{F} = \mathbb{R}`$, and a _complex vector space_ if its field of scalars is the field of complex numbers, $`\mathbb{F} = \mathbb{C}`$.

<!-- pdf2md:indent -->
As a familiar example, we might consider the vectors in $`\mathbb{R}^{n}`$ of the form

<a id="eq-1.17"></a>

```math
\boldsymbol{v} = ( v_{1} ,\dots ,v_{n} ) . \qquad \text{(1.17)}
```

These form a real vector space under addition. We could also consider the space of states of a spin-$`\frac{1}{2}`$ particle,

<a id="eq-1.18"></a>

```math
c_{+} | + \rangle + c_{-} | - \rangle , \qquad \text{(1.18)}
```

with $`c_{\pm} \in \mathbb{C}`$, which form a complex vector space. A more interesting example of a vector space is the space of all real functions $`f ( x )`$ on the interval $`[ 0 , 1 ] .`$

<!-- pdf2md:indent -->
A subset $`V \subset W`$ of a vector space $`W`$ is a _subspace_ of $`W`$ if it itself is a vector space over the field of scalars of $`W`$. A _ray_ is a subspace of a vector space $`V`$ of the form $`\{ c | \alpha \rangle | c \in \mathbb{F} \}`$, for some $`| \alpha \rangle \in V`$.

<!-- pdf2md:indent -->
A collection of vectors $`| \alpha_{1} \rangle ,\dots , | \alpha_{n} \rangle \in V`$ is _linearly independent_ if and only if the statement

<a id="eq-1.19"></a>

```math
\sum_{j = 1}^{n} c_{j} | \alpha_{j} \rangle = 0 \qquad \text{(1.19)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec1.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/MIT8_321F17_lec1.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a> <sup>Lecture 1 8.321 Quantum Theory I, Fall 2017</sup>

implies that $`c_{j} = 0`$ for all $`j = 1 ,\dots ,n`$. A collection of vectors $`\{| \alpha_{j} \rangle \}`$ is _maximally linearly independent_ if it is linearly independent and there exists no state $`| \beta \rangle \in V`$ such that the collection $`\{| \alpha_{j} \rangle , | \beta \rangle \}`$ is linearly independent. In this case, $`\{| \alpha_{j} \rangle \}`$ is called a _basis_ for $`V`$, and the number of elements $`n`$ in the collection is called the _dimension_ of $`V`$, denoted dim $`V`$. The dimension of a vector space can be finite or infinite, and if infinite, can be either countable (also called denumerable) or uncountable.

<!-- pdf2md:indent -->
Let’s consider some examples. A finite-dimensional vector space with which we are already familiar is $`\mathbb{R}^{n}`$, which has dim $`\mathbb{R}^{n} = n`$. An example of a infinite-dimensional vector space is the space of square-integrable functions on the interval [0$`,`$ 1] with $`f ( 0 ) = f`$(1) = 0. This is a countable vector space: we can expand such a function $`f ( x )`$ as

<a id="eq-1.20"></a>

```math
f ( x ) = \sum_{k = 1}^{\infty} c_{k} \sin ( \pi kx ) , \qquad \text{(1.20)}
```

which provides a countable basis of functions for this space.

<!-- pdf2md:indent -->
Similarly, we can consider the vector space of square integrable functions on $`( -\infty , \infty )`$. More surprisingly, this vector space also has countable dimension. A clean way to see this is to produce a countable basis for this space: one such basis is the set of eigenfunctions of the simple harmonic oscillator. These eigenfunctions are all square-integrable, and any other wavefunction can be expanded in this basis. The oscillator eigenfunctions are labelled by integers, so this shows that this space is countable. This may seem confusing, because another basis we might use is the position basis, where our basis elements are Dirac delta functions at each position; the problem with this approach is that the Dirac delta function is not itself square-integrable.


---

[← Syllabus](01-syllabus.md) · [Contents](00-contents.md) · [Lecture 2 Notes →](03-lecture-2-notes.md)
