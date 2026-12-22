[← Lecture 1 Notes](02-lecture-1-notes.md) · [Contents](00-contents.md) · [Lecture 3 Notes →](04-lecture-3-notes.md)

---

# Lecture 2 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/MIT8_321F17_lec2.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-2-sep-11-2017"></a>Lecture 2 (Sep. 11, 2017)

## <a id="s-2-1-more-relevant-math"></a>2.1 More Relevant Math

**2.1.1 Inner Products**

Last time, we discussed the concept of a maximally linearly independent set, which is a set $`\{| \alpha_{j} \rangle \}`$ of vectors that are linearly independent, and such that there exists no $`| \beta \rangle`$ such that $`\{| \alpha_{j} \rangle , | \beta \rangle \}`$ is linearly independent. In this case, $`\{| \alpha_{j} \rangle \}`$ forms a basis for $`V`$. If $`| \alpha_{1} \rangle ,\dots , | \alpha_{n} \rangle`$ form a basis for $`V`$, then any vector $`| \beta \rangle`$ can be decomposed in terms of the basis vectors as

<a id="eq-2.1"></a>

```math
| \beta \rangle = \sum_{i} c_{i} | \alpha_{i} \rangle . \qquad \text{(2.1)}
```

<!-- pdf2md:indent -->
Next, we discuss the concept of an inner product (we will assume that $`V`$ is a vector space $`\mathbb{C}`$). A (Hermitian) _inner product_ is a map $`( \cdot , \cdot ) : V \times V \to \mathbb{C}`$ with the following properties:

1. For all $`c \in \mathbb{C}`$ and $`| \alpha \rangle , | \beta \rangle \in V`$, we have

<a id="eq-2.2"></a>

```math
\begin{aligned} ( | \alpha \rangle ,c | \beta \rangle ) &= c ( | \alpha \rangle , | \beta \rangle ) , \\ ( c | \alpha \rangle , | \beta \rangle ) &= c^{*} ( | \alpha \rangle , | \beta \rangle ) , \end{aligned} \qquad \text{(2.2)}
```

where $`c^{*}`$ is the complex conjugate of $`c`$.

2. For all $`| \alpha \rangle , | \beta \rangle \in V`$,

<a id="eq-2.3"></a>

```math
( | \alpha \rangle , | \beta \rangle )^{*} = ( | \beta \rangle , | \alpha \rangle ) . \qquad \text{(2.3)}
```

```math
3 . \text{ For all } | \alpha \rangle , | \beta \rangle , | \beta^{\prime} \rangle \in V ,
```

<a id="eq-2.4"></a>

```math
( | \alpha \rangle , | \beta \rangle + | \beta^{\prime} \rangle ) = ( | \alpha \rangle , | \beta \rangle ) + ( | \alpha \rangle , | \beta^{\prime} \rangle ) . \qquad \text{(2.4)}
```

4. For all $`| \alpha \rangle \in V`$,

<a id="eq-2.5"></a>

```math
( | \alpha \rangle , | \alpha \rangle ) \geq 0 , \qquad \text{(2.5)}
```

and if $`( | \alpha \rangle , | \alpha \rangle ) = 0`$, then $`| \alpha \rangle`$ is the zero ket, $`| \alpha \rangle = 0`$.

<!-- pdf2md:indent -->
Let’s consider some examples. First, consider $`V = \mathbb{C}^{n}`$, whose vectors are of the form

<a id="eq-2.6"></a>

```math
| z \rangle = \begin{pmatrix} z_{1} \\ \vdots \\ z_{n} \end{pmatrix} , \quad z_{1} ,\dots ,z_{n} \in \mathbb{C} . \qquad \text{(2.6)}
```

One definition of an inner product on this space is

<a id="eq-2.7"></a>

```math
( | z \rangle , | w \rangle ) = z_{1}^{*} w_{1} + z_{2}^{*} w_{2} + \cdots + z_{n}^{*} w_{n} , \qquad \text{(2.7)}
```

which we can check satisfies all of the required properties of an inner product.

<!-- pdf2md:indent -->
A more exciting example is the vector space of square-integrable functions on the interval $`[ 0 , 1 ] ,`$

<a id="eq-2.8"></a>

<!-- pdf2md:fix V = \{ f : [ 0 , 1 ] \to \mathbb{C} \left| \int_{0}^{1} d xf^{*} ( x ) f ( x ) < \infty \right\} , \} \qquad \text{(2.8)} -->

```math
V = \left\{ f : [ 0 , 1 ] \to \mathbb{C} \middle| \int_{0}^{1} d x f^{*} ( x ) f ( x ) < \infty \right\} , \qquad \text{(2.8)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The outer braces and the bar between them had come out mispaired, with a brace too many at the end.

<div align="right"><a href="pdf/MIT8_321F17_lec2.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/MIT8_321F17_lec2.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>

as we discussed in the last lecture, which can be endowed with the inner product

<a id="eq-2.9"></a>

```math
( f,g ) = \int_{0}^{1} d xf^{*} ( x ) g ( x ) . \qquad \text{(2.9)}
```

<!-- pdf2md:indent -->
Now we introduce a bit of terminology. The vectors we have been discussing are referred to as _kets_. Two kets are _orthogonal_ if $`( | \alpha \rangle , | \beta \rangle ) = 0`$. The _norm_ of a ket is given by

<a id="eq-2.10"></a>

```math
N : = \sqrt{( | \alpha \rangle , | \alpha \rangle )} : = \| | \alpha \rangle \| . \qquad \text{(2.10)}
```

Using this norm, we can normalize any nonzero ket by defining

<a id="eq-2.11"></a>

```math
| \tilde{\alpha} \rangle = \frac{1}{N} | \alpha \rangle , \qquad \text{(2.11)}
```

which has

<a id="eq-2.12"></a>

```math
( | \tilde{\alpha} \rangle , | \tilde{\alpha} \rangle ) = 1 . \qquad \text{(2.12)}
```

**2.1.2 Dual Space**

Now we introduce the dual space. The space $`V`$ that we have described so far is the space of kets $`| \alpha \rangle`$. The _dual space_ $`V^{*}`$ is the space of objects called _bras_, which is “dual” to the ket space. To every $`| \alpha \rangle \in V`$, we associate a bra $`\langle \alpha |\in V^{*}`$, and define an operation between bras and kets,

<a id="eq-2.13"></a>

```math
\langle \alpha | \beta \rangle : = ( | \alpha \rangle , | \beta \rangle ) . \qquad \text{(2.13)}
```

This shows us the motivation for these names: when we combine a bra and a ket, we get a “bra(c)ket.”

<!-- pdf2md:indent -->
Consider the space of linear functionals $`\gamma : V \to \mathbb{C}`$. We introduce the notation $`\gamma \to \langle \gamma |`$, such that for any basis $`\{| \alpha_{j} \rangle \}`$, the statement

<a id="eq-2.14"></a>

```math
\gamma : | \alpha_{j} \rangle \mapsto c_{j} \qquad \text{(2.14)}
```

implies that

<a id="eq-2.15"></a>

```math
\langle \gamma | \alpha_{j} \rangle = c_{j} . \qquad \text{(2.15)}
```

We see that the dual space is just the space of linear functionals on $`V`$. The $`\{ \gamma \}`$ form an $`n`$-dimensional vector space $`V^{*}`$, where $`n`$ = dim $`V`$. We then have a duality $`V \leftrightarrow V^{*}`$, given by $`| \alpha \rangle \leftrightarrow \langle \alpha |`$. Note that scalars are conjugated under this duality, so that for all $`c \in \mathbb{C}`$ and $`| \alpha \rangle \in V`$, $`c | \alpha \rangle \leftrightarrow c^{*} \langle \alpha |`$.

**2.1.3 Orthonormal Bases**

An _orthonormal basis_ is a basis $`\{| \phi_{i} \rangle \}`$ such that

<a id="eq-2.16"></a>

```math
\langle \phi_{i} | \phi_{j} \rangle = \delta_{ij} , \qquad \text{(2.16)}
```

where $`\delta_{ij}`$ is the Kronecker delta. We know that we can write any ket in the form

<a id="eq-2.17"></a>

```math
| \alpha \rangle = \sum_{i} c_{i} | \phi_{i} \rangle . \qquad \text{(2.17)}
```

If the $`| \phi_{i} \rangle`$ form an orthonormal basis, then we find that $`c_{i} = \langle \phi_{i} | \alpha \rangle`$. Thus, if we have an orthonormal basis, then we can write any ket in the form

<a id="eq-2.18"></a>

```math
| \alpha \rangle = \sum_{i} | \phi_{i} \rangle \langle \phi_{i} | \alpha \rangle . \qquad \text{(2.18)}
```

These is an example of a _completeness relation_.

<div align="right"><a href="pdf/MIT8_321F17_lec2.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p7" href="pdf/MIT8_321F17_lec2.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>

**2.1.4 Operators**

Recall the second postulate of quantum mechanics: observables are represented in quantum mechanics as Hermitian operators acting on the Hilbert space $`\mathcal{H}`$ (from here on out, we will consider states in the Hilbert space $`\mathcal{H}`$ rather than an arbitrary vector space $`V`$). In order to understand this statement, we first need to understand what an operator is, and then we must understand what a Hermitian operator is.

<!-- pdf2md:indent -->
An _operator_ is an object that acts on a ket and returns another ket. Thus, if $`X`$ is an operator, then $`X`$ acts on a ket $`| \alpha \rangle \in \mathcal{H}`$ as

<a id="eq-2.19"></a>

```math
X ( | \alpha \rangle ) : = X | \alpha \rangle \in \mathcal{H} , \qquad \text{(2.19)}
```

where the right-hand side is a naming convention. Two operators $`A`$ and $`B`$ are said to be _equal_ $`( A = B )`$ if and only if $`A | \alpha \rangle = B | \alpha \rangle`$ for all $`| \alpha \rangle \in \mathcal{H}`$.

<!-- pdf2md:indent -->
We introduce an addition operation ‘+’ on the space of operators, which is commutative and associative: for all operators $`X,Y,Z`$, we have

<a id="eq-2.20"></a>

```math
\begin{aligned} X + Y &= Y + X, \\ X + ( Y + Z ) &= ( X + Y ) + Z. \end{aligned} \qquad \text{(2.20)}
```

<!-- pdf2md:indent -->
We will primarily be interested in linear operators: a _linear_ operator $`X`$ satisfies the property

<a id="eq-2.21"></a>

```math
X ( c_{\alpha} | \alpha \rangle + c_{\beta} | \beta \rangle ) = c_{\alpha} X | \alpha \rangle + c_{\beta} X | \beta \rangle \qquad \text{(2.21)}
```

for all $`c_{\alpha} ,c_{\beta} \in \mathbb{F}`$ and $`| \alpha \rangle , | \beta \rangle \in \mathcal{H}`$. We can also define the notion of an anti-linear operator: an _anti-linear_ operator $`X`$ satisfies

<a id="eq-2.22"></a>

```math
X ( c_{\alpha} | \alpha \rangle + c_{\beta} | \beta \rangle ) = c_{\alpha}^{*} X | \alpha \rangle + c_{\beta}^{*} X | \beta \rangle \qquad \text{(2.22)}
```

for all $`c_{\alpha} ,c_{\beta} \in \mathbb{F}`$ and $`| \alpha \rangle , | \beta \rangle \in \mathcal{H}`$.

<!-- pdf2md:indent -->
We can also define an action of these same operators on the dual space, which will be a right action of the form $`\langle \beta | X`$ for $`\langle \beta | \in \mathcal{H}^{*}`$. We define this object via its inner product with kets, by requiring that it satisfy the property

<a id="eq-2.23"></a>

```math
( \langle \beta | X ) | \alpha \rangle = \langle \beta | ( X | \alpha \rangle ) \qquad \text{(2.23)}
```

for all $`| \alpha \rangle \in \mathcal{H}`$. Using an orthonormal basis $`\{| \phi_{j} \rangle \}`$, we can then express this bra as

<a id="eq-2.24"></a>

```math
\langle \beta | X = \sum_{j} \langle \beta | X | \phi_{j} \rangle \langle \phi_{j} | . \qquad \text{(2.24)}
```

<!-- pdf2md:indent -->
We also define multiplication of operators, such that for all operators $`X,Y`$ and $`| \alpha \rangle \in \mathcal{H}`$,

<a id="eq-2.25"></a>

```math
( XY ) | \alpha \rangle = X ( Y | \alpha \rangle ) . \qquad \text{(2.25)}
```

This multiplication is not necessarily commutative, $`XY \neq YX`$, but it is associative,

<a id="eq-2.26"></a>

```math
X ( YZ ) = ( XY ) Z = XYZ. \qquad \text{(2.26)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec2.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p8" href="pdf/MIT8_321F17_lec2.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>

**2.1.5 Operators as Matrices in a Given Basis**

In a given basis, the action of an operator can be expressed by a matrix. To see this, we first define the identity operator $`𝟙`$, which satisfies

<a id="eq-2.27"></a>

```math
𝟙 | \alpha \rangle = | \alpha \rangle \qquad \text{(2.27)}
```

for all $`| \alpha \rangle \in \mathcal{H}`$. Given an orthonormal basis $`|\{ a^{\prime} \} \rangle`$ (notation from Sakurai), the identity operator can be expressed in the form

<a id="eq-2.28"></a>

```math
𝟙 = \sum_{a^{\prime}} \left| a^{\prime} \right\rangle \left\langle a^{\prime} \right| . \qquad \text{(2.28)}
```

<!-- pdf2md:indent -->
We can use Eq. ([2.28](#eq-2.28)) to write any operator $`X`$ in the form

<a id="eq-2.29"></a>

```math
\begin{aligned} X &= 𝟙 X 𝟙 \\ &= \left( \sum_{a^{\prime}} \left| a^{\prime} \right\rangle \left\langle a^{\prime} \right| \right) X \left( \sum_{a^{\prime \prime}} |* a^{\prime \prime} \rangle \langle a^{\prime \prime} | \right) \\ &= \sum_{a^{\prime} ,a^{\prime \prime}} \left| a^{\prime} \right\rangle \left\langle a^{\prime} \middle| X \middle| a^{\prime \prime} \right\rangle \left\langle a^{\prime \prime} \right| . \end{aligned} \qquad \text{(2.29)}
```

Note that $`\langle a^{\prime} | X | a^{\prime \prime} \rangle \in \mathbb{C}`$ is simply a number. Thus, all information about $`X`$ is equivalently contained in the complex numbers $`\langle a^{\prime} | X | a^{\prime \prime} \rangle`$, given any orthonormal basis $`|\{ a^{\prime} \} \rangle`$. This defines an $`n \times n`$ matrix with complex entries corresponding to each operator $`X`$. For this reason, we will often use the words “operator” and “matrix” interchangeably if the chosen basis is clear, even though the concept of an operator is more fundamental.

**2.1.6 Adjoint Operators**

For each operator $`X`$, we define its _adjoint operator_ (also called the _Hermitian conjugate_) $`X^{\dagger}`$ to be the operator satisfying

<a id="eq-2.30"></a>

```math
X^{\dagger} | \alpha \rangle \leftrightarrow \langle \alpha | X \qquad \text{(2.30)}
```

under the duality $`\mathcal{H} \leftrightarrow \mathcal{H}^{*}`$. If $`X^{\dagger} = X`$, then the operator $`X`$ is called _self-adjoint_ or _Hermitian_. (Note that in infinite-dimensional spaces, the concepts of self-adjointness and Hermiticity are technically distinct. We may discuss this later in the course.) Note that $`( XY )^{\dagger} = Y^{\dagger} X^{\dagger}`$. The proof of this fact is straightforward: For arbitrary $`| \alpha \rangle \in \mathcal{H}`$, consider the kets defined by

<a id="eq-2.31"></a>

```math
| \beta \rangle = Y | \alpha \rangle , \quad | \gamma \rangle = X | \beta \rangle . \qquad \text{(2.31)}
```

Their dual bras are then defined by

<a id="eq-2.32"></a>

```math
\langle \alpha | Y^{\dagger} = \langle \beta | , \quad \langle \beta | X^{\dagger} = \langle \gamma | . \qquad \text{(2.32)}
```

From these definitions, we have

<a id="eq-2.33"></a>

```math
XY | \alpha \rangle = | \gamma \rangle , \quad \langle \alpha | Y^{\dagger} X^{\dagger} = \langle \gamma | . \qquad \text{(2.33)}
```

Taking the dual of the first equation in ([2.33](#eq-2.33)) yields

<a id="eq-2.34"></a>

```math
\langle \alpha | ( XY )^{\dagger} = \langle \gamma | , \qquad \text{(2.34)}
```

which we can compare with the second equation in ([2.33](#eq-2.33)) to yield ($`XY )^{\dagger} = Y^{\dagger} X^{\dagger}`$.

<!-- pdf2md:indent -->
This same concept has a well-defined meaning for matrices. As we have seen, any operator has the same information content as an $`n \times n`$ matrix, where $`n`$ = dim $`\mathcal{H}`$. If $`M`$ is a matrix corresponding to the operator $`X`$, then $`X^{\dagger}`$ corresponds to the matrix found by conjugating the entries of the transpose $`M^{T}`$. This matrix is denoted as $`M^{\dagger}`$, and is also called the _Hermitian conjugate_. A matrix satisfying $`M^{\dagger} = M`$ is called a _Hermitian_ matrix.

<div align="right"><a href="pdf/MIT8_321F17_lec2.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p9" href="pdf/MIT8_321F17_lec2.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>

**2.1.7 Operator Examples**

As a first example of an operator, we define the outer product. Given a ket $`| \alpha \rangle \in \mathcal{H}`$ and a bra $`\langle \beta | \in \mathcal{H}^{*}`$, we define the operator

<a id="eq-2.35"></a>

```math
\mathcal{O} = | \alpha \rangle \langle \beta | \qquad \text{(2.35)}
```

to be their _outer product_. This is an operator: for all $`| \gamma \rangle \in \mathcal{H}`$, we have

<a id="eq-2.36"></a>

```math
\mathcal{O} | \gamma \rangle = | \alpha \rangle \langle \beta | \gamma \rangle . \qquad \text{(2.36)}
```

Taking the dual of this equation, we find

<a id="eq-2.37"></a>

```math
\begin{aligned} \langle \gamma | \mathcal{O}^{\dagger} &= \langle \beta | \gamma \rangle^{*} \langle \alpha | \\ &= \langle \gamma | \beta \rangle \langle \alpha | , \end{aligned} \qquad \text{(2.37)}
```

and so we conclude that

<a id="eq-2.38"></a>

```math
\mathcal{O}^{\dagger} = | \beta \rangle \langle \alpha | . \qquad \text{(2.38)}
```

<!-- pdf2md:indent -->
As a second example, consider the Hilbert space $`\mathcal{H}`$ of square-integrable functions on $`( -\infty , \infty )`$, with inner product

<a id="eq-2.39"></a>

```math
\langle f_{1} | f_{2} \rangle = \int_{-\infty}^{\infty} d xf_{1}^{*} ( x ) f_{2} ( x ) \qquad \text{(2.39)}
```

for $`| f_{1} \rangle , | f_{2} \rangle \in \mathcal{H}`$. Now consider the operator $`A = \tfrac{d}{d x}`$. Using integration by parts, we see that

<a id="eq-2.40"></a>

```math
\int_{-\infty}^{\infty} d xf_{1}^{*} ( x ) \frac{d}{d x} f_{2} ( x ) = \int_{-\infty}^{\infty} d x \left( - \frac{d}{d x} f_{1}^{*} ( x ) \right) f_{2} ( x ) , \qquad \text{(2.40)}
```

telling us that

<a id="eq-2.41"></a>

```math
\left\langle f_{1} \middle| \frac{d}{d x} \middle| f_{2} \right\rangle = - \left\langle f_{2} \middle| \frac{d}{d x} \middle| f_{1} \right\rangle^{*} . \qquad \text{(2.41)}
```

Thus,

<a id="eq-2.42"></a>

```math
\left( \frac{d}{d x} \right)^{\dagger} = - \frac{d}{d x} . \qquad \text{(2.42)}
```

Operators satisfying $`A^{\dagger} = - A`$ are called _anti-Hermitian_. We can make this into a Hermitian operator by multiplying it by the imaginary unit (or its negative):

<a id="eq-2.43"></a>

```math
\left( - i \frac{d}{d x} \right)^{\dagger} = - i \frac{d}{d x} . \qquad \text{(2.43)}
```

You may recognize this as the momentum operator in one-dimensional quantum mechanics.<br>
A third example is the identity operator $`𝟙`$, which we have already seen.

<!-- pdf2md:indent -->
For some operators, we can define an inverse operator: for an operator $`A`$, its inverse operator $`A^{- 1}`$ (if it exists) satisfies

<a id="eq-2.44"></a>

```math
A^{- 1} A = AA^{- 1} = 𝟙 . \qquad \text{(2.44)}
```

Inverse operators are not guaranteed to exist.

<!-- pdf2md:indent -->
Of special interest to us are unitary operators: a _unitary_ operator $`U`$ is one that satisfies $`U^{- 1} = U^{\dagger}`$. These are useful because they preserve the inner product:

<a id="eq-2.45"></a>

```math
\left( \langle \beta | U^{\dagger} \right) ( U | \alpha \rangle ) = \left\langle \beta \middle| U^{- 1} U \middle| \alpha \right\rangle = \langle \beta | \alpha \rangle . \qquad \text{(2.45)}
```

<!-- pdf2md:indent -->
We are also interested in _projection_ operators, which are operators $`A`$ satisfying $`A^{2} = A`$. An example of a projection operator is $`A = | \alpha \rangle \langle \alpha |`$, for some $`| \alpha \rangle \in \mathcal{H}`$.

<div align="right"><a href="pdf/MIT8_321F17_lec2.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p10" href="pdf/MIT8_321F17_lec2.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 10]</sup></a> <sup>Lecture 2 8.321 Quantum Theory I, Fall 2017</sup>

**2.1.8 Eigenstates and Eigenvalues**

If, for some operator $`A`$ and ket $`| \alpha \rangle \in \mathcal{H}`$, we have

<a id="eq-2.46"></a>

```math
A | \alpha \rangle = a | \alpha \rangle , \qquad \text{(2.46)}
```

with $`a \in \mathbb{C}`$, then $`| \alpha \rangle`$ is an _eigenket_ or _eigenstate_ of the operator $`A`$, with _eigenvalue_ $`a`$. The _spectrum_ of an operator $`A`$ is the set of its eigenvalues $`\{ a \}`$.

<!-- pdf2md:indent -->
We now prove an important theorem regarding the eigenkets and eigenvalues of Hermitian operators.

<a id="theorem-1"></a>**Theorem 1** (Spectral Theorem)**.** _If_ $`A`$ _is a Hermitian operator,_ $`A = A^{\dagger}`$_, then_

_1. all eigenvalues_ $`a_{i}`$ _of_ $`A`$ _are real, and_

_2. eigenkets of_ $`A`$ _with distinct eigenvalues are orthogonal._

<a id="theorem-1-proof"></a>_Proof._ Suppose that for some Hermitian operator $`A`$ and kets $`| a^{\prime} \rangle , | a^{\prime \prime} \rangle \in \mathcal{H}`$ we have

<a id="eq-2.47a"></a>

```math
A \left| a^{\prime} \right\rangle = a^{\prime} \left| a^{\prime} \right\rangle , \qquad \text{(2.47a)}
```

<a id="eq-2.47b"></a>

```math
\left\langle a^{\prime \prime} | A = \left\langle a^{\prime \prime} | ( a^{\prime \prime} )^{*} . \right. \right. \qquad \text{(2.47b)}
```

Multiplying Eq. ([2.47a](#eq-2.47a)) by $`\langle a^{\prime \prime} |`$ on the left and multiplying Eq. ([2.47b](#eq-2.47b)) by $`| a^{\prime} \rangle`$ on the right yields

<a id="eq-2.48a"></a>

```math
\left\langle a^{\prime \prime} \middle| A \middle| a^{\prime} \right\rangle = a^{\prime} \left\langle a^{\prime \prime} \middle| a^{\prime} \right\rangle , \qquad \text{(2.48a)}
```

<a id="eq-2.48b"></a>

```math
\left\langle a^{\prime \prime} \middle| A \middle| a^{\prime} \right\rangle = \left( a^{\prime \prime} \right)^{*} \left\langle a^{\prime \prime} \middle| a^{\prime} \right\rangle . \qquad \text{(2.48b)}
```

Comparing Eqs. ([2.48a](#eq-2.48a)) and ([2.48b](#eq-2.48b)), we see that

<a id="eq-2.49"></a>

```math
\left[ \left( a^{\prime \prime} \right)^{*} - a^{\prime} \right] \left\langle a^{\prime \prime} \middle| a^{\prime} \right\rangle = 0 . \qquad \text{(2.49)}
```

If $`| a^{\prime} \rangle = | a^{\prime \prime} \rangle`$, then this proves that $`( a^{\prime} )^{*} = a^{\prime}`$, which means that $`a^{\prime} \in \mathbb{R}`$. If $`| a^{\prime} \rangle \neq | a^{\prime \prime} \rangle`$ and we have $`a^{\prime} \neq a^{\prime \prime}`$, then this proves that $`\langle a^{\prime \prime} | a^{\prime} \rangle = 0`$, i.e., $`| a^{\prime} \rangle`$ and $`| a^{\prime \prime} \rangle`$ are orthogonal. This completes the proof.

<!-- pdf2md:indent -->
If we normalize each eigenket $`| a_{i} \rangle`$ of a Hermitian operator, so that $`\langle a_{i} | a_{i} \rangle = 1`$, and have chosen the eigenkets so that distinct eigenkets with the same eigenvalue are orthogonal, then Thm. 1 tells us that we have

<a id="eq-2.50"></a>

```math
\langle a_{i} | a_{j} \rangle = \delta_{ij} , \qquad \text{(2.50)}
```

i.e., the normalized eigenkets are orthonormal. We can then decompose

<a id="eq-2.51"></a>

```math
A = \sum_{a} a | a \rangle \langle a | . \qquad \text{(2.51)}
```

We can check that for some eigenket $`| b \rangle`$, we have

<a id="eq-2.52"></a>

```math
A | b \rangle = \sum_{a} a | a \rangle \langle a | b \rangle = \sum_{a} a | a \rangle \delta_{ab} = b | b \rangle . \qquad \text{(2.52)}
```

Note that the equation

<a id="eq-2.53"></a>

```math
𝟙 = \sum_{a} | a \rangle \langle a | \qquad \text{(2.53)}
```

is simply a special case of Eq. ([2.51](#eq-2.51)).


---

[← Lecture 1 Notes](02-lecture-1-notes.md) · [Contents](00-contents.md) · [Lecture 3 Notes →](04-lecture-3-notes.md)
