[← Lecture 3 Notes](04-lecture-3-notes.md) · [Contents](00-contents.md) · [Lecture 5 Notes →](06-lecture-5-notes.md)

---

# Lecture 4 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p21" href="pdf/MIT8_321F17_lec4.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 21]</sup></a> <sup>Lecture 4 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-4-sep-18-2017"></a>Lecture 4 (Sep. 18, 2017)

<a id="01-4-1-measurement"></a>

## 4.1 Measurement

**4.1.1 Spin-**$`\frac{1}{2}`$ **Systems**

Last time, we said that a general state in a spin-$`\frac{1}{2}`$ system can be written as

<a id="eq-4.1"></a>

```math
| \psi \rangle = c_{+} | + \rangle + c_{-} | - \rangle , \qquad \text{(4.1)}
```

where $`| + \rangle , | - \rangle \in \mathcal{H}`$ are eigenstates of $`S^{z}`$ and $`c_{+} ,c_{-} \in \mathbb{C}`$. We noted that only the relative phase between $`c_{+}`$ and $`c_{-}`$ was physically relevant.

<!-- pdf2md:indent -->
Assume that $`| \psi \rangle`$ is normalized, so that $`\langle \psi | \psi \rangle = 1`$, which implies that

<a id="eq-4.2"></a>

```math
| c_{+} |^{2} + | c_{-} |^{2} = 1 . \qquad \text{(4.2)}
```

Now consider what happens when we measure $`S_{z}`$. We find

<a id="eq-4.3"></a>

```math
\begin{aligned} \text{ Prob } \left( S^{z} = + \frac{\hbar}{2} \right) &= | \langle + | \psi \rangle |^{2} = | c_{+} |^{2} , \\ \text{ Prob } \left( S^{z} = - \frac{\hbar}{2} \right) &= | \langle - | \psi \rangle |^{2} = | c_{-} |^{2} . \end{aligned} \qquad \text{(4.3)}
```

<!-- pdf2md:indent -->
We now want to consider a measurement of spin along an arbitrary axis $`\hat{\boldsymbol{n}}`$ . In general, we have

<a id="eq-4.4"></a>

```math
\text{ Prob } \left( \vec{S} \cdot \hat{\boldsymbol{n}} = \pm \frac{\hbar}{2} \right) = | \left\langle \vec{S} \cdot \hat{\boldsymbol{n}} = \pm \tfrac{\hbar}{2} \middle| \psi \right\rangle |^{2} , \qquad \text{(4.4)}
```

where

<a id="eq-4.5"></a>

```math
\left| \vec{S} \cdot \hat{\boldsymbol{n}} = \pm \tfrac{\hbar}{2} \right\rangle \qquad \text{(4.5)}
```

is the eigenket of the operator $`\vec{S} \cdot \hat{\boldsymbol{n}}`$ with the eigenvalue $`\pm \tfrac{\hbar}{2}`$. This uses the fact that the eigenvalues of the spin projection along any axis are always $`\pm \tfrac{\hbar}{2}`$. We can deduce this by noting that we could have chosen any axis originally as the quantization axis, but you should also try to prove it by expressing a general $`\vec{S} \cdot \hat{\boldsymbol{n}}`$ as a matrix and computing its eigenvalues.

<!-- pdf2md:indent -->
For example, the eigenkets of $`S^{x}`$ are

<a id="eq-4.6"></a>

```math
\left| S^{x} = + \tfrac{\hbar}{2} \right\rangle = \frac{1}{\sqrt{2}} ( | + \rangle \pm | - \rangle ) , \qquad \text{(4.6)}
```

with eigenvalues $`\pm \tfrac{\hbar}{2}`$. We can prove this using the fact that $`S^{x}`$ corresponds to the matrix

<a id="eq-4.7"></a>

```math
S^{x} \leftrightarrow \frac{\hbar \sigma^{x}}{2} = \frac{\hbar}{2} \begin{pmatrix} 0 & 1 \\ 1 & 0 \end{pmatrix} . \qquad \text{(4.7)}
```

We can then compute

<a id="eq-4.8"></a>

```math
\begin{aligned} \text{ Prob } \left( S^{x} = + \frac{\hbar}{2} \right) &= | \left\langle S^{x} = + \tfrac{\hbar}{2} \middle| \psi \right\rangle |^{2} \\ &= \left| \frac{1}{\sqrt{2}} ( \langle + | + \langle - | ) ( c_{+} | + \rangle + c_{-} | - \rangle ) \right|^{2} \\ &= \left| \frac{1}{\sqrt{2}} ( c_{+} + c_{-} ) \right|^{2} \\ &= \frac{1}{2} | c_{+} + c_{-} |^{2} . \end{aligned} \qquad \text{(4.8)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec4.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 21]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p22" href="pdf/MIT8_321F17_lec4.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 22]</sup></a> <sup>Lecture 4 8.321 Quantum Theory I, Fall 2017</sup>

**4.1.2 The Stern–Gerloch Filter Revisited**

Recall the experiment discussed in the first lecture, in which we feed a beam of spin-$`\frac{1}{2}`$ atoms through a region of spatially-varying magnetic field, resulting in the beam splitting into two beams, one of which has $`S^{z} = + \tfrac{\hbar}{2}`$ and the other of which has $`S^{z} = - \tfrac{\hbar}{2}`$. We discussed several thought experiments using such filters oriented along various axes:

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>First, we discussed feeding the beam through a $`z`$-axis filter, and then taking the $`S^{z} = + \tfrac{\hbar}{2}`$ output and feeding it through yet another $`z`$-axis filter. The result is that all of the atoms come out of the filter with $`S^{z} = + \tfrac{\hbar}{2}`$. This corresponds to the collapse of the wavefunction; the wavefunction has collapsed after the first measurement, and so the second measurement returns the same result without further altering the wavefunction.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>Next, we considered feeding the beam through a $`z`$-axis filter, and then taking the $`S^{z} = + \tfrac{\hbar}{2}`$ output and feeding it through an $`x`$-axis filter. The result is that 50% of the atoms come out with each of $`S^{x} = \pm \tfrac{\hbar}{2}`$. We can see this from the calculation in Eq. ([4.8](#eq-4.8)), with $`c_{+} = 1 ,c_{-} = 0`$.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>Finally, we considered feeding the beam through a $`z`$-axis filter, feeding the $`S^{z} = + \tfrac{\hbar}{2}`$ output through an $`x`$-axis filter, and then feeding the $`S^{x} = + \tfrac{\hbar}{2}`$ output through another $`z`$-axis filter. The result is again that 50% of the atoms come out with each of $`S^{z} = \pm \tfrac{\hbar}{2}`$. In this context, we reached the conclusion that we cannot simultaneously measure $`S^{z}`$ and $`S^{x}`$. These are incompatible observables.

</div>

<a id="02-4-2-compatible-and-incompatible-observables"></a>

## 4.2 Compatible and Incompatible Observables

We have seen that $`S^{z}`$ and $`S^{x}`$ cannot be simultaneously sharp (just like $`x`$ and $`p`$). When can two observables be simultaneously sharp? Let $`A,B`$ be two Hermitian operators corresponding to two observables. If we measure $`A`$, then the wavefunction collapses to one of the eigenstates $`| a \rangle`$ of $`A`$ with eigenvalue $`a`$. We next want to measure $`B`$ and see what happens. Suppose that $`| a \rangle`$ is also an eigenstate of $`B`$ with eigenvalue $`b`$; in this case, measuring $`B`$ will return the corresponding eigenvalue $`b`$. If we remeasure $`A`$, then we will once again find the result $`a`$. Any measurements of these two operators will always return sharp values, without changing the state after the first measurement.

<!-- pdf2md:indent -->
Thus, the operators $`A,B`$ can be simultaneously measured to have sharp values if and only if _all_ eigenstates of $`A`$ are also eigenstates of $`B`$. Two such observables are called _compatible_, and two observables not satisfying this relation are called _incompatible_. We can make this statement more concise. If the eigenstates of $`A`$ are exactly those of $`B`$, then $`A`$ and $`B`$ are simultaneously diagonalizable, which occurs if and only if $`[ A,B ] = 0`$ (we proved this in the last lecture). This is the concise condition for compatibility: two observables are compatible if and only if the corresponding operators commute.

<!-- pdf2md:indent -->
As an example, for the spin- $`\frac{1}{2}`$ system, the operators $`S^{2} = S_{x}^{2} + S_{y}^{2} + S_{z}^{2}`$ and $`S^{z}`$ (or the spin along any given axis) are compatible operators, while $`S^{z}`$ and $`S^{x}`$ are incompatible. Note that

<a id="eq-4.9"></a>

```math
[ S^{z} ,S^{x} ] = i \hbar S^{y} \neq 0 . \qquad \text{(4.9)}
```

<!-- pdf2md:indent -->
Given a Hilbert space, we can ask what is the maximum number of mutually compatible observables we can find. A _complete set of commuting observables_ is a set of observables $`\{ A,B,C,\dots \}`$ such that all pairwise commutators vanish,

<a id="eq-4.10"></a>

```math
[ A,B ] = [ A,C ] = [ B,C ] = \cdots = 0 , \qquad \text{(4.10)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec4.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 22]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p23" href="pdf/MIT8_321F17_lec4.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 23]</sup></a> <sup>Lecture 4 8.321 Quantum Theory I, Fall 2017</sup>

and such that for any $`a,b,c,\dots`$, there is at most one solution to the eigenvalue equation

<a id="eq-4.11"></a>

```math
\begin{aligned} A | \alpha \rangle &= a | \alpha \rangle , \\ B | \alpha \rangle &= b | \alpha \rangle , \\ C | \alpha \rangle &= c | \alpha \rangle , \\ & \quad \vdots \end{aligned} \qquad \text{(4.11)}
```

<a id="03-4-3-the-generalized-uncertainty-relation"></a>

## 4.3 The Generalized Uncertainty Relation

Consider two observables $`A`$ and $`B`$. If we measure $`A`$, we want to discuss the variance of the probability distribution of possible outcomes. We do this in the standard way: we define the variance of $`A`$ as

<a id="eq-4.12"></a>

```math
\begin{aligned} \Delta A^{2} &= \left\langle ( A - \langle A \rangle )^{2} \right\rangle \\ &= \left\langle A^{2} \right\rangle - \langle A \rangle^{2} \\ &= \left\langle \psi \middle| A^{2} \middle| \psi \right\rangle - ( \langle \psi | A | \psi \rangle )^{2} . \end{aligned} \qquad \text{(4.12)}
```

If $`| \psi \rangle = | a \rangle`$ is an eigenket of $`A`$ with eigenvalue $`a`$, then

<a id="eq-4.13"></a>

```math
\begin{aligned} \left\langle \psi \middle| A^{2} \middle| \psi \right\rangle &= a^{2} , \\ \langle \psi | A | \psi \rangle &= a, \end{aligned} \qquad \text{(4.13)}
```

so $`\Delta A^{2} = 0`$. In general, however, the variance will not vanish.

<!-- pdf2md:indent -->
We further define the standard deviation $`\Delta A = \sqrt{\Delta A^{2}}`$. The uncertainty relation states that

<a id="eq-4.14"></a>

```math
\Delta A \Delta B \geq \frac{1}{2} | \langle [ A,B ] \rangle | . \qquad \text{(4.14)}
```

(Note that this is not the strongest possible form of the uncertainty relation, but it is the most commonly seen form.)

<a id="proof-1"></a>_Proof._ We will make use of the Cauchy–Schwarz inequality: for all $`| a \rangle , | b \rangle \in \mathcal{H}`$,

<a id="eq-4.15"></a>

```math
| \langle a | b \rangle |^{2} \leq \langle a | a \rangle \langle b | b \rangle . \qquad \text{(4.15)}
```

<!-- pdf2md:indent -->
For a general $`| \psi \rangle`$, define the operators

<a id="eq-4.16"></a>

```math
\begin{aligned} \delta A &= A - \langle A \rangle , \\ \delta B &= B -| B \rangle , \end{aligned} \qquad \text{(4.16)}
```

and the states

<a id="eq-4.17"></a>

```math
\begin{aligned} | a \rangle &= \delta A | \psi \rangle , \\ | b \rangle &= \delta B | \psi \rangle . \end{aligned} \qquad \text{(4.17)}
```

Applying the Cauchy–Schwarz inequality, we then have

<a id="eq-4.18"></a>

```math
| \langle \psi | \delta A\delta B | \psi \rangle |^{2} \leq \left\langle \psi \middle| ( \delta A )^{2} \middle| \psi \right\rangle \left\langle \psi \middle| ( \delta B )^{2} \middle| \psi \right\rangle . \qquad \text{(4.18)}
```

<!-- pdf2md:indent -->
Note that $`\delta A`$ and $`\delta B`$ are Hermitian, but there is no guarantee that their product is Hermitian. However, we know that we can write

<a id="eq-4.19"></a>

```math
\delta A\delta B = \frac{\delta A\delta B + \delta B\delta A}{2} + \frac{\delta A\delta B - \delta B\delta A}{2} . \qquad \text{(4.19)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec4.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 23]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p24" href="pdf/MIT8_321F17_lec4.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 24]</sup></a> <sup>Lecture 4 8.321 Quantum Theory I, Fall 2017</sup>

The first term on the right-hand side is Hermitian, while the second is anti-Hermitian. We can write this more concisely as

<a id="eq-4.20"></a>

```math
\delta A\delta B = \frac{1}{2} \{ A,B \} + \frac{1}{2} [ A,B ] . \qquad \text{(4.20)}
```

Thus,

<a id="eq-4.21"></a>

```math
\langle \delta A\delta B \rangle = \frac{1}{2} \langle \{ \delta A,\delta B \} \rangle + \frac{1}{2} \langle [ \delta A,\delta B ] \rangle . \qquad \text{(4.21)}
```

The first term on the right-hand side must be real, as the eigenvalues of any Hermitian operator are real, and the second term on the right-hand side must be imaginary, because any anti-Hermitian operator can be written as $`i`$ times a Hermitian operator. Thus, the squared modulus of this quantity will simply be the sum of the squared moduli of each of these terms. We then have

<a id="eq-4.22"></a>

```math
| \langle \delta A\delta B \rangle |^{2} = \frac{1}{4} \left( | \langle \{ \delta A,\delta B \} \rangle |^{2} + | \langle [ \delta A, \delta B ] \rangle |^{2} \right) . \qquad \text{(4.22)}
```

This statement leads to the strongest form of the inequality, but also implies the weaker statement

<a id="eq-4.23"></a>

```math
| \langle \delta A\delta B \rangle |^{2} \geq \frac{1}{4} | \langle [ \delta A,\delta B ] \rangle |^{2} . \qquad \text{(4.23)}
```

<!-- pdf2md:indent -->
Now, note that

<a id="eq-4.24"></a>

```math
[ \delta A,\delta B ] = [ A - \langle A \rangle ,B - \langle B \rangle ] = [ A,B ] , \qquad \text{(4.24)}
```

so we have

<a id="eq-4.25"></a>

```math
| \langle \delta A\delta B \rangle |^{2} \geq \frac{1}{4} | \langle [ A,B ] \rangle |^{2} . \qquad \text{(4.25)}
```

<!-- pdf2md:indent -->
Returning to Eq. ([4.18](#eq-4.18)), we then see that

<a id="eq-4.26"></a>

```math
\Delta A^{2} \Delta B^{2} \geq | \langle \delta A\delta B \rangle |^{2} \geq \frac{1}{4} | \langle [ A,B ] \rangle |^{2} , \qquad \text{(4.26)}
```

which completes the proof.

<a id="04-4-4-position-and-momentum"></a>

## 4.4 Position and Momentum

We will now move on to study observables with continuous eigenvalues. In order to do so, we need to work with infinite-dimensional Hilbert spaces. Consider any Hermitian operator $`\xi`$ with a continuous spectrum

<a id="eq-4.27"></a>

```math
\xi \left| \xi^{\prime} \right\rangle = \xi^{\prime} \left| \xi^{\prime} \right\rangle , \quad \xi^{\prime} \in \mathbb{R} . \qquad \text{(4.27)}
```

<!-- pdf2md:indent -->
How should w regard the overlap ofe t ow states, $`\langle \xi^{\prime} | \xi^{\prime \prime} \rangle`$? For a discrete spectrum, we know that the overlap of two distinct (normalized) eigenkets of a Hermitian operator are orthonormal. We want to appropriately generalize this statement. For a discrete spectrum, the orthonormality condition is stated as

<a id="eq-4.28"></a>

```math
\left\langle a \middle| a^{\prime} \right\rangle = \delta_{aa^{\prime}} . \qquad \text{(4.28)}
```

In the continuous case, we generalize this to

<a id="eq-4.29"></a>

```math
\left\langle \xi^{\prime} \middle| \xi^{\prime \prime} \right\rangle = \delta \left( \xi^{\prime} - \xi^{\prime \prime} \right) , \qquad \text{(4.29)}
```

where the Dirac delta “function” $`\delta ( x )`$ is defined to be the object satisfying

<a id="eq-4.30"></a>

```math
\int_{-\infty}^{\infty} d x\delta ( x ) = 1 \qquad \text{(4.30)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec4.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 24]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p25" href="pdf/MIT8_321F17_lec4.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 25]</sup></a> <sup>Lecture 4 8.321 Quantum Theory I, Fall 2017</sup>

with $`\delta ( x ) = 0`$ for all $`x \neq 0`$. This has the property

<a id="eq-4.31"></a>

```math
\int_{-\infty}^{\infty} d x\delta ( x ) f ( x ) = f ( 0 ) . \qquad \text{(4.31)}
```

We can think of this as the limit of a sequence of increasingly peaked functions centered at $`x = 0`$, each with total area 1.

<!-- pdf2md:indent -->
We will also generalize the complete relation

<a id="eq-4.32"></a>

```math
𝟙 = \sum_{a} | a \rangle \langle a | \qquad \text{(4.32)}
```

that is familiar from the discrete spectrum case. For continuous spectra, the equivalent statement is

<a id="eq-4.33"></a>

```math
𝟙 = \int_{-\infty}^{\infty} d \xi^{\prime} \left| \xi^{\prime} \right\rangle \left\langle \xi^{\prime} \right| . \qquad \text{(4.33)}
```

This is called _resolution of the identity_. For an arbitrary state $`| \psi \rangle`$, we then have

<a id="eq-4.34"></a>

```math
| \psi \rangle = \int_{-\infty}^{\infty} d \xi^{\prime} \left| \xi^{\prime} \right\rangle \left\langle \xi^{\prime} \middle| \psi \right\rangle . \qquad \text{(4.34)}
```

We can express an arbitrary inner product as

<a id="eq-4.35"></a>

```math
\left\langle \psi^{\prime} \middle| \psi \right\rangle = \int_{-\infty}^{\infty} d \xi^{\prime} \left\langle \psi^{\prime} \middle| \xi^{\prime} \right\rangle \left\langle \xi^{\prime} \middle| \psi \right\rangle . \qquad \text{(4.35)}
```


---

[← Lecture 3 Notes](04-lecture-3-notes.md) · [Contents](00-contents.md) · [Lecture 5 Notes →](06-lecture-5-notes.md)
