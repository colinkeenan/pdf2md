[← Lecture 2 Notes](03-lecture-2-notes.md) · [Contents](00-contents.md) · [Lecture 4 Notes →](05-lecture-4-notes.md)

---

# Lecture 3 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p11" href="pdf/MIT8_321F17_lec3.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 11]</sup></a> <sup>Lecture 3 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-3-sep-13-2017"></a>Lecture 3 (Sep. 13, 2017)

<a id="01-3-1-even-more-math"></a>

## 3.1 Even More Math

**3.1.1 More on Matrix Representations**

Last time, we described that in a given basis, there is an exact correspondence between $`n \times n`$ matrices and operators, where $`n`$ is the dimension of the Hilbert space. Let $`\{| a \rangle \}`$ form an orthonormal basis, so that any state $`| \alpha \rangle`$ can be expanded as

<a id="eq-3.1"></a>

```math
| \alpha \rangle = \sum_{a} \langle a | \alpha \rangle | a \rangle : = \sum_{a} c_{\alpha a} | a \rangle . \qquad \text{(3.1)}
```

<!-- pdf2md:indent -->
Similarly, any operator $`X`$ can be expressed in the form

<a id="eq-3.2"></a>

```math
X = \sum_{a_{i} ,a_{j}} | a_{i} \rangle \langle a_{i} | X | a_{j} \rangle \langle a_{j} | . \qquad \text{(3.2)}
```

In this basis, all of the information of the operator $`X`$ is contained in the matrix

<a id="eq-3.3"></a>

```math
X_{ij} = \langle a_{i} | X | a_{j} \rangle . \qquad \text{(3.3)}
```

The terminology is that the $`X_{ij}`$ are _matrix elements_ of $`X`$ between states $`| a_{i} \rangle`$ and $`| a_{j} \rangle`$. As an exercise, you can check that the matrix elements of the product operator $`XY`$ are given by $`\sum_{j} X_{ij} Y_{jk}`$, where $`X_{ij}`$ and $`Y_{jk}`$ are the matrix elements of the operators $`X`$ and $`Y`$ in some basis, respectively.

<!-- pdf2md:indent -->
We define the _trace_ of an operator $`A`$ as

<a id="eq-3.4"></a>

```math
\operatorname{Tr} A = \sum_{i} \langle a_{i} | A | a_{i} \rangle = \sum_{i} A_{ii} . \qquad \text{(3.4)}
```

If the $`| a_{i} \rangle`$ are chosen to be eigenvectors of $`A`$, then $`A_{ii} = a_{i}`$, so the trace becomes

<a id="eq-3.5"></a>

```math
\operatorname{Tr} A = \sum_{i} a_{i} . \qquad \text{(3.5)}
```

This is a statement of the familiar fact that the trace of an operator is the sum of its eigenvalues.

**3.1.2 Unitary Transformations**

Suppose we are given two orthonormal bases $`\{| a_{i} \rangle \}`$ and $`\{| b_{i} \rangle \}`$. How are these bases related? We can define an operator $`U`$ by the action

<a id="eq-3.6"></a>

```math
U | a_{i} \rangle = | b_{i} \rangle . \qquad \text{(3.6)}
```

This implies that

<a id="eq-3.7"></a>

```math
\langle b_{i} | = \langle a_{i} | U^{\dagger} , \qquad \text{(3.7)}
```

by definition of the adjoint.

<!-- pdf2md:indent -->
Note that we can write

<a id="eq-3.8"></a>

```math
U = U 𝟙 = U \sum_{i} | a_{i} \rangle \langle a_{i} | = \sum_{i} | b_{i} \rangle \langle a_{i} | , \qquad \text{(3.8)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec3.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 11]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p12" href="pdf/MIT8_321F17_lec3.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 12]</sup></a> <sup>Lecture 3 8.321 Quantum Theory I, Fall 2017</sup>

so the operator $`U`$ is simply the sum of the outer products of corresponding vectors from each basis. Then we have

<a id="eq-3.9"></a>

```math
U^{\dagger} = \sum_{i} | a_{i} \rangle \langle b_{i} | , \qquad \text{(3.9)}
```

from which we find that

<a id="eq-3.10"></a>

```math
\begin{aligned} UU^{\dagger} &= \sum_{i,j} | b_{i} \rangle \langle a_{i} | a_{j} \rangle \langle b_{j} | \\ &= \sum_{i} | b_{i} \rangle \langle b_{i} | \\ &= 𝟙 . \end{aligned} \qquad \text{(3.10)}
```

Thus, we see that $`U`$ is unitary. Unitary transformations are precisely those that transform from one orthonormal basis to another.

<!-- pdf2md:indent -->
Consider now a vector $`| \alpha \rangle`$ and two distinct bases $`\{| a_{i} \rangle \}`$ and $`\{| b_{i} \rangle \}`$. We can express $`| \alpha \rangle`$ in two ways as

<a id="eq-3.11"></a>

```math
| \alpha \rangle = \sum_{i} c_{i} | a_{i} \rangle = \sum_{i} d_{i} | b_{i} \rangle . \qquad \text{(3.11)}
```

How are these two sets of coefficients $`\{ c_{i} \}`$ and $`\{ d_{i} \}`$ related? Using the definition of $`U`$, we can write

<a id="eq-3.12"></a>

```math
\begin{aligned} | \alpha \rangle &= \sum_{j} d_{j} | b_{j} \rangle \\ &= \sum_{j} d_{j} U | a_{j} \rangle \\ &= \sum_{i,j} d_{j} | a_{i} \rangle \langle a_{i} | U | a_{j} \rangle . \end{aligned} \qquad \text{(3.12)}
```

Thus, we see that

<a id="eq-3.13"></a>

```math
c_{ij} = \sum_{i,j} \langle a_{i} | U | a_{j} \rangle d_{j} = U_{ij} d_{j} , \qquad \text{(3.13)}
```

where we have introduced the shorthand notation in which repeated indices are assumed to be summed over (from now on, we will explicitly state the cases when we are not using this convention). Note that the $`U_{ij}`$ are simply the matrix elements of the operator $`U`$.

<!-- pdf2md:indent -->
A similar approach can be used to show that for any operator that can be expressed in two different bases as

<a id="eq-3.14"></a>

```math
X = \sum_{i} | a_{i} \rangle X_{ij} \langle a_{j} | = \sum_{k\ell} | b_{k} \rangle Y_{k\ell} \langle b_{\ell} | , \qquad \text{(3.14)}
```

the matrix elements in the two different bases are related by

<a id="eq-3.15"></a>

```math
X_{ij} = U_{ik} Y_{k\ell} U_{\ell j}^{\dagger} . \qquad \text{(3.15)}
```

We leave the proof as an exercise.

**3.1.3 Diagonalization of Hermitian Operators**

<a id="theorem-2"></a>**Theorem 2.** _A Hermitian matrix_ $`H_{ij} = \langle \phi_{i} | H | \phi_{j} \rangle`$ _can always be diagonalized by a unitary transformation._

<div align="right"><a href="pdf/MIT8_321F17_lec3.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 12]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p13" href="pdf/MIT8_321F17_lec3.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 13]</sup></a> <sup>Lecture 3 8.321 Quantum Theory I, Fall 2017</sup>

<a id="theorem-2-proof"></a>_Proof._ Consider a general orthonormal basis $`\{| \phi_{i} \rangle \}`$, and let $`\{| h_{i} \rangle \}`$ be the orthonormal basis of eigenstates of the operator $`H`$ — such a basis exists because $`H`$ is Hermitian. Because these are both orthonormal bases, there exists a unitary transformation $`U`$ such that $`| h_{i} \rangle = U | \phi_{i} \rangle`$. Using this operator, we can then write

<a id="eq-3.16"></a>

```math
\delta_{ij} h_{i} = \langle h_{i} | H | h_{j} \rangle = \langle \phi_{i} | U^{\dagger} HU | \phi_{j} \rangle , \qquad \text{(3.16)}
```

where the first expression on the left is _not_ summed over $`i`$. Thus, we see that $`U_{ik}^{\dagger} H_{k\ell} U_{\ell j}`$ is a diagonal matrix. This completes the proof.

**3.1.4 Simultaneous Diagonalization**

<a id="theorem-3"></a>**Theorem 3.** _Two (diagonalizable) operators_ $`A,B`$ _are simultaneously diagonalizable if and only if_ $`[ A,B ] = 0`$_, where_ $`[ \cdot , \cdot ]`$ _is the commutator._

<a id="theorem-3-proof"></a>_Proof._ Let there be a basis $`\{| a_{i} \rangle \}`$ for which the diagonalizable operators $`A,B`$ have

<a id="eq-3.17"></a>

```math
A | a_{i} \rangle = a_{i} | a_{i} \rangle , \quad B | a_{i} \rangle = b_{i} | a_{i} \rangle . \qquad \text{(3.17)}
```

This is a basis in which $`A`$ and $`B`$ are simultaneously diagonal. In this case, we see that

<a id="eq-3.18"></a>

```math
AB | a_{i} \rangle = a_{i} b_{i} | a_{i} \rangle = BA | a_{i} \rangle , \qquad \text{(3.18)}
```

and so $`AB = BA`$. This proves the forward direction.

<!-- pdf2md:indent -->
Now consider two diagonalizable operators $`A,B`$ that commute, $`AB = BA`$, and let $`\{| a_{i} \rangle \}`$ be a basis of eigenvectors of $`A`$,

<a id="eq-3.19"></a>

```math
A | a_{i} \rangle = a_{i} | a_{i} \rangle . \qquad \text{(3.19)}
```

Then we have

<a id="eq-3.20"></a>

```math
\begin{aligned} A ( B | a_{i} \rangle ) &= AB | a_{i} \rangle \\ &= BA | a_{i} \rangle \\ &= Ba_{i} | a_{i} \rangle \\ &= a_{i} ( B | a_{i} \rangle ) , \end{aligned} \qquad \text{(3.20)}
```

so $`B | a_{i} \rangle`$ is an eigenket of $`A`$ with eigenvalue $`a_{i}`$. In general, this means that $`B`$ is block diagonal in the basis $`\{| a_{i} \rangle \}`$ (once we have ordered the basis so as to group eigenkets of $`A`$ with the same eigenvalue), with each block corresponding to a single eigenvalue of $`A`$. We can then diagonalize $`B`$ within each block, which will leave $`A`$ diagonal, thereby simultaneously diagonalizing $`A`$ and $`B`$. Visually, we have

<a id="eq-3.21"></a>

<!-- pdf2md:fix A = \begin{pmatrix} a_{1} & & & & & & \\ & \ddots & & & & & \\ & & a_{1} & & & & \\ & & & a_{2} & & & \\ & & & & \ddots & & \\ & & & & & a_{2} & \\ & & & & & & \ddots \end{pmatrix} , \quad B = \begin{pmatrix} B_{1} & & \\ & B_{2} & \\ & & \ddots \end{pmatrix} , \qquad \text{(3.21)} -->

```math
A = \begin{pmatrix} a_{1} & & & & & & \\ & \ddots & & & & & \\ & & a_{1} & & & & \\ & & & a_{2} & & & \\ & & & & \ddots & & \\ & & & & & a_{2} & \\ & & & & & & \ddots \end{pmatrix} , \quad B = \begin{pmatrix} B_{1} & & \\ & B_{2} & \\ & & \ddots \end{pmatrix} , \qquad \text{(3.21)}
```

where the $`B_{i}`$ are $`k_{i} \times k_{i}`$ blocks, with $`k_{i}`$ the number of occurrences of the eigenvalue $`a_{i}`$ on the diagonal of $`A`$. Diagonalizing the block $`B_{i}`$ only mixes eigenkets of $`A`$ with the same eigenvalue, so we can diagonalize $`B`$ while leaving $`A`$ diagonal. This proves the backward direction.

<a id="02-3-2-measurement"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p14" href="pdf/MIT8_321F17_lec3.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 14]</sup></a> <sup>Lecture 3 8.321 Quantum Theory I, Fall 2017</sup>

## 3.2 Measurement

Consider a quantum mechanical system. We know that the state of such a system consists of a normalized state $`| \psi \rangle \in \mathcal{H}`$, and observables are represented by Hermitian operators acting in the Hilbert space $`\mathcal{H}`$. Recall the third postulate, regarding measurement:

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">a. </span>The possible results of measuring $`A`$ are the eigenvalues of $`a_{i}`$ of $`A`$.

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">b. </span>Once a measurement is done, and the result is $`a_{i}`$ for some $`i`$, the system “collapses” to an eigenket $`| a_{i} \rangle`$ with a sharp value of $`A`$: if we perform a measurement again instantaneously, we are guaranteed to get the same value as the first measurement.

</div>

<div class="item" style="clear:both;padding-left:1.4em">

<span style="display:inline-block;white-space:nowrap;width:1.4em;margin-left:-1.4em">c. </span>The probability that a measurement gives the result $`A = a_{i}`$ is given by

<a id="eq-3.22"></a>

```math
\begin{aligned} \text{ Prob } ( A = a_{i} ) &= \sum_{j : a_{j} = a_{i}} | \langle a_{j} | \psi \rangle |^{2} \\ &= \sum_{j : a_{j} = a_{i}} \langle \psi | a_{j} \rangle \langle a_{j} | \psi \rangle \\ &= \langle \psi | M_{a_{i}} | \psi \rangle , \end{aligned} \qquad \text{(3.22)}
```

where we have defined the _measurement operator_

<a id="eq-3.23"></a>

```math
M_{a_{i}} : = \sum_{j : a_{j} = a_{i}} | a_{j} \rangle \langle a_{j} | . \qquad \text{(3.23)}
```

This operator is the projector onto the subspace with $`A = a_{i}`$.

If we simplify to the case where there is only one eigenket with eigenvalue $`a_{i}`$. Then

<a id="eq-3.24"></a>

```math
\text{ Prob } ( A = a_{i} ) = | \langle a_{i} | \psi \rangle |^{2} . \qquad \text{(3.24)}
```

</div>

Historically, there has been a lot of worry about the collapse of the wavefunction. In the modern language, there is a way to understand this collapse in a very palatable way, which we may discuss later in the course.

<!-- pdf2md:indent -->
The concept of measurement is worth pondering. Consider making a measurement on a state, and then immediately making another measurement on it. Can we actually do this? Say our measurement is to see if there is a photon hitting our detector. Prior to measurement, the state consists of a detector and a photon. After measurement, there is a click, and the photon is gone. How can we remeasure? We must separately consider measurements that destroy our state and ones that do not. Measurements that do not destroy the state are called “non-demolition measurements.”

**3.2.1 Comments**

1. We have said that

<a id="eq-3.25"></a>

```math
\text{ Prob } ( A = a_{i} ) = \sum_{j : a_{j} = a_{i}} | \langle a_{j} | \psi \rangle |^{2} . \qquad \text{(3.25)}
```

This can only make sense if the value on the right-hand side is non-negative, and the sum of these probabilities over all eigenvalues is 1. It is clear that the right-hand side is non-negative,<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/MIT8_321F17_lec3.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 14]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p15" href="pdf/MIT8_321F17_lec3.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 15]</sup></a> <sup>Lecture 3 8.321 Quantum Theory I, Fall 2017</sup></span> as is the sum of non-negative numbers, and we see that

<a id="eq-3.26"></a>

```math
\begin{aligned} \sum_{i} \text{ Prob } ( A = a_{i} ) &= \sum_{j} | \langle a_{j} | \psi \rangle |^{2} \\ &= \sum_{j} \langle \psi | a_{j} \rangle \langle a_{j} | \psi \rangle \\ &= \langle \psi | \psi \rangle \\ &= 1 , \end{aligned} \qquad \text{(3.26)}
```

because the state $`| \psi \rangle`$ is assumed to be normalized.

2. For any observable $`A`$ and state $`| \psi \rangle`$, the _expectation value_ of $`A`$ is

<a id="eq-3.27"></a>

```math
\begin{aligned} \langle A \rangle : &= \sum_{a_{i}} a_{i} \text{ Prob } ( A = a_{i} ) \\ &= \sum_{a_{i}} a_{i} \sum_{j : a_{j} = a_{i}} \langle \psi | a_{j} \rangle \langle a_{j} | \psi \rangle \\ &= \langle \psi | A | \psi \rangle , \end{aligned} \qquad \text{(3.27)}
```

where in the final line we have used

<a id="eq-3.28"></a>

```math
A = \sum_{a_{i}} a_{i} | a_{i} \rangle \langle a_{i} | . \qquad \text{(3.28)}
```

<a id="03-3-3-spin-frac12-systems"></a>

## 3.3 Spin-$`\frac{1}{2}`$ Systems

Consider a spin-$`\frac{1}{2}`$ system. The state space is spanned by the eigenstates of, for example, $`S^{z}`$. We denote the state with $`S^{z} = \tfrac{\hbar}{2}`$ by $`| + \rangle`$ and the state with $`S^{z} = - \tfrac{\hbar}{2}`$ by $`| - \rangle`$. As a set, the Hilbert space is then

<a id="eq-3.29"></a>

<!-- pdf2md:fix \mathcal{H} = \{ \left\{ | \psi \rangle = c_{+} | + \rangle + c_{i} | - \rangle \right| c_{\pm} \in \mathbb{C} , | c_{+} |^{2} + | c_{-} |^{2} = 1 \} . \qquad \text{(3.29)} -->

```math
\mathcal{H} = \left\{ | \psi \rangle = c_{+} | + \rangle + c_{i} | - \rangle \middle| c_{\pm} \in \mathbb{C} , | c_{+} |^{2} + | c_{-} |^{2} = 1 \right\} . \qquad \text{(3.29)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The braces and the bar between them had come out mispaired. (The page prints c_i before |−⟩, as here.)

This is a subspace of the two-dimensional complex vector space $`\mathbb{C}^{2}`$.

<!-- pdf2md:indent -->
The states $`| \psi \rangle`$ and $`e^{i\lambda} | \psi \rangle`$, for some $`\lambda \in \mathbb{R}`$, are physically equivalent by definition (the Hilbert space is actually the space above quotiented by this equivalence relation), so the only physically relevant phase information in a state is the relative phase of the coefficients $`( c_{+} ,c_{-} )`$. We can then parameterize these coefficients in the form

<a id="eq-3.30"></a>

```math
c_{+} = \cos \frac{\theta}{2} , \quad c_{-} = e^{i\phi} \sin \frac{\theta}{2} , \qquad \text{(3.30)}
```

with $`0 \leq \theta <\pi`$ and $`0 \leq \phi < 2 \pi`$. Specifying these two angles specifies the state exactly, and we note that specifying these angles is equivalent to specifying a point on the surface of the unit sphere $`S^{2}`$. This parametrization of the Hilbert space is known as the _Bloch sphere_. For example, the north pole of the Bloch sphere has $`c_{+} = 1 ,c_{-} = 0`$, and so represents the state $`| \psi \rangle = | + \rangle`$, while the south pole has $`c_{+} = 0 ,c_{-} = 1`$, and so represents the state $`| \psi \rangle = | - \rangle`$.

<!-- pdf2md:indent -->
We will now define several important operators in this space. The identity operator is

<a id="eq-3.31"></a>

```math
𝟙 = | + \rangle \langle + | + | - \rangle \langle - | , \qquad \text{(3.31)}
```

which can be represented by a matrix

<a id="eq-3.32"></a>

```math
𝟙 = \begin{pmatrix} 1 & 0 \\ 0 & 1 \end{pmatrix} . \qquad \text{(3.32)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec3.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 15]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p16" href="pdf/MIT8_321F17_lec3.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 16]</sup></a> <sup>Lecture 3 8.321 Quantum Theory I, Fall 2017</sup>

Keep in mind that using an equals sign here is an abuse of notation, as the matrix representation of an operator is formally distinct from the operator itself. The operator $`S^{z}`$ is given by

<a id="eq-3.33"></a>

```math
S^{z} = \frac{\hbar}{2} ( | + \rangle \langle + | - | - \rangle \langle - | ) = \frac{\hbar \sigma^{z}}{2} = \frac{\hbar}{2} \begin{pmatrix} 1 & 0 \\ 0 & - 1 \end{pmatrix} , \qquad \text{(3.33)}
```

where $`\sigma^{z}`$ is the third Pauli matrix. Similarly, we can write

<a id="eq-3.34"></a>

```math
\begin{aligned} S^{x} &= \frac{\hbar}{2} ( | + \rangle \langle - | + | - \rangle \langle + | ) = \frac{\hbar \sigma^{x}}{2} = \frac{\hbar}{2} \begin{pmatrix} 0 & 1 \\ 1 & 0 \end{pmatrix} \\ S^{y} &= \frac{- i \hbar}{2} ( | + \rangle \langle - | - | - \rangle \langle + | ) = \frac{\hbar \sigma^{y}}{2} = \frac{\hbar}{2} \begin{pmatrix} 0 & - i \\ i & 0 \end{pmatrix} . \end{aligned} \qquad \text{(3.34)}
```

We can check explicitly (left as an exercise) that these operators satisfy

<a id="eq-3.35"></a>

```math
\begin{aligned} \left[ S^{a} ,S^{b} \right] &= i \hbar \epsilon^{abc} S^{c} \\ \left\{ S^{a} , S^{b} \right\} &= \frac{\hbar^{2}}{2} \delta^{ab} 𝟙 \\ S^{2} : &= S^{a} S^{a} = \frac{3}{4} \hbar^{2} 𝟙 \\ \left[ S^{2} ,S^{a} \right] &= 0 , \end{aligned} \qquad \text{(3.35)}
```

where $`[ \cdot , \cdot ]`$ is the commutator, $`\{\cdot , \cdot \}`$ is the anticommutator, and $`\epsilon^{abc}`$ is the totally antisymmetric three-index tensor (known as the _Levi–Civita symbol_).


---

[← Lecture 2 Notes](03-lecture-2-notes.md) · [Contents](00-contents.md) · [Lecture 4 Notes →](05-lecture-4-notes.md)
