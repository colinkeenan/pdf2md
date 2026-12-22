[← Lecture 4 Notes](05-lecture-4-notes.md) · [Contents](00-contents.md) · [Lecture 6 Notes →](07-lecture-6-notes.md)

---

# Lecture 5 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p22" href="pdf/MIT8_321F17_lec5.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 22]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-5-sep-20-2017"></a>Lecture 5 (Sep. 20, 2017)

<a id="01-5-1-the-position-operator"></a>

## 5.1 The Position Operator

In the last class, we talked about operators with a continuous spectrum. A prime example is the position operator. Let’s first consider a particle in $`d = 1`$. We define $`x`$ as the position operator, with corresponding eigenstates $`| x^{\prime} \rangle`$ satisfying

<a id="eq-5.1"></a>

```math
x | x^{\prime} \rangle = x^{\prime} | x^{\prime} \rangle . \qquad \text{(5.1)}
```

Here, we are using the Sakurai notation, where operators are symbols with no hats or primes, and the eigenstates are named by their eigenvalues.

<!-- pdf2md:indent -->
We postulate that the $`| x^{\prime} \rangle`$ form a complete set of states for the Hilbert space. This means that we can expand any state $`| \psi \rangle`$ as

<a id="eq-5.2"></a>

```math
| \psi \rangle = \int_{-\infty}^{\infty} d x^{\prime} | x^{\prime} \rangle \langle x^{\prime} | \psi \rangle . \qquad \text{(5.2)}
```

In particular, the identity can be resolved as

<a id="eq-5.3"></a>

<!-- pdf2md:fix 𝟙 = \int_{-\infty}^{\infty} d x^{\prime} | x^{\prime} \rangle \langle x^{\prime} | . \qquad \text{(5.3)} -->

```math
𝟙 = \int_{-\infty}^{\infty} d x^{\prime} | x^{\prime} \rangle \langle x^{\prime} | . \qquad \text{(5.3)}
```

**5.1.1 Measurement of Position**

Imagine an experiment in which we measure the position of a particle, which could come in the form of a detector that registers a click when a particle enters the detector. Any physical detector will have some finite resolution, below which we cannot resolve the precise location of the particle. Assume we have a detector that detects a particle when it is between $`x^{\prime} - \tfrac{\Delta}{2}`$ and $`x^{\prime} + \tfrac{\Delta}{2}`$.

<!-- pdf2md:indent -->
We will now modify our “collapse” postulate from earlier in the course. After measurement, the state of the particle will be such that a second measurement of $`x`$ will yield a value between $`x^{\prime} - \tfrac{\Delta}{2}`$ and $`x^{\prime} + \tfrac{\Delta}{2}`$ . Mathematically, this means that an initial state

<a id="eq-5.4"></a>

```math
| \psi \rangle = \int_{-\infty}^{\infty} d x^{\prime} | x^{\prime} \rangle \langle x^{\prime} | \psi \rangle \qquad \text{(5.4)}
```

is sent by the measurement to a state

<a id="eq-5.5"></a>

```math
| \psi \rangle \to | \psi^{\prime} \rangle = \int_{x^{\prime} - \tfrac{\Delta}{2}}^{x^{\prime} + \tfrac{\Delta}{2}} d x^{\prime \prime} | x^{\prime \prime} \rangle \langle x^{\prime \prime} | \psi \rangle . \qquad \text{(5.5)}
```

<!-- pdf2md:indent -->
We assume that the resolution $`\Delta`$ is small by comparison with the length scale of variation of $`\langle x^{\prime \prime} | \psi \rangle`$. Then, we can approximate this function to be constant over the range $`\left[ x^{\prime} - \tfrac{\Delta}{2} ,x^{\prime} + \tfrac{\Delta}{2} \right]`$, in which case we find

<a id="eq-5.6"></a>

```math
\text{ Prob } ( \text{ detection } ) = | \langle x^{\prime} | \psi \rangle |^{2} \Delta . \qquad \text{(5.6)}
```

Taking the resolution to be infinitesimal, $`\Delta \to`$ d$`x^{\prime}`$, this statement becomes

<a id="eq-5.7"></a>

```math
\text{ Prob } ( \text{ detection } ) = | \langle x^{\prime} | \psi \rangle |^{2} d x^{\prime} . \qquad \text{(5.7)}
```

This is the expected statement: the probability density at a point is the squared modulus of the wavefunction at that point. The total probability that the particle exists is

<a id="eq-5.8"></a>

```math
\text{ Prob } ( \text{ particle is somewhere } ) = \int_{-\infty}^{\infty} d x^{\prime} | \langle x^{\prime} | \psi \rangle |^{2} = 1 , \qquad \text{(5.8)}
```

which is true if $`\langle \psi | \psi \rangle = 1`$. The _position-space wavefunction_ is defined as

<a id="eq-5.9"></a>

```math
\langle x^{\prime} | \psi \rangle : = \psi ( x^{\prime} ) . \qquad \text{(5.9)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec5.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 22]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p23" href="pdf/MIT8_321F17_lec5.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 23]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>

**5.1.2 Hilbert Spaces**

We now make a brief aside about the actual definition of a Hilbert space. We generalize our notion of a vector space to the infinite-dimensional case. Consider any sequence of states in the space that has the property that for any $`\epsilon > 0`$, if we look sufficiently far along in the sequence, any two states in the sequence after that point will be closer together than $`\epsilon`$ under the metric induced by the inner product. The additional property beyond those of a vector space that a Hilbert space has, called completeness, is that all such sequences must converge to another state in the space. In practice, this means that we can approximate any given state arbitrarily well by a series expansion. For more information on Hilbert spaces, see the handwritten notes or the notes from Recitation 1.

**5.1.3 Generalizing to Particles in Dimension** $`d`$

So far we have talked about particles moving in only one dimension. We want to generalize this to particles moving in $`d`$ dimensions for arbitrary $`d`$. In this case, there are $`d`$ position operators,

<a id="eq-5.10"></a>

```math
\vec{x} = ( x_{1} ,\dots ,x_{d} ) . \qquad \text{(5.10)}
```

We assert that the $`\{ x_{i} \}`$ are a set of compatible observables, meaning that we can simultaneously measure each of them. This allows us to know the position of a particle along all axes at the same time. (It is interesting to consider what happens if we relax this assumption, for example, if we have a particle in two dimensions where the $`x`$ and $`y`$ operators do not commute. We will discuss such a system later in the course.)

<!-- pdf2md:indent -->
We can then find a complete set of states that are simultaneous eigenstates of each of the position operators, which we label as

<a id="eq-5.11"></a>

```math
\vec{x} | \vec{x}^{\prime} \rangle = \vec{x}^{\prime} | \vec{x}^{\prime} \rangle , \qquad \text{(5.11)}
```

and then we proceed as in the $`d = 1`$ case.

<a id="02-5-2-the-momentum-operator"></a>

## 5.2 The Momentum Operator

In the position basis, the momentum operator is given by the familiar expression

<a id="eq-5.12"></a>

```math
p_{i} = - i \hbar \frac{\partial}{\partial x_{i}} . \qquad \text{(5.12)}
```

On the space of square-integrable functions $`\psi ( x )`$, this operator acts as

<a id="eq-5.13"></a>

```math
p\psi ( x ) = - i \hbar \frac{d \psi}{d x} . \qquad \text{(5.13)}
```

<!-- pdf2md:indent -->
From this, we see that

<a id="eq-5.14"></a>

```math
[ x,p ] \psi = - i \hbar \left( x \frac{d \psi}{d x} - \frac{d}{d x} ( x\psi ) \right) = i \hbar \psi ( x ) , \qquad \text{(5.14)}
```

from which we conclude that

<a id="eq-5.15"></a>

```math
[ x,p ] = i \hbar . \qquad \text{(5.15)}
```

<!-- pdf2md:indent -->
Applying the generalized uncertainty principle,

<a id="eq-5.16"></a>

```math
\Delta A \Delta B \geq \frac{1}{2} | \langle [ A,B ] \rangle | , \qquad \text{(5.16)}
```

we find the Heisenberg uncertainty principle,

<a id="eq-5.17"></a>

```math
\Delta x \Delta p \geq \frac{\hbar}{2} . \qquad \text{(5.17)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec5.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 23]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p24" href="pdf/MIT8_321F17_lec5.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 24]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>

**5.2.1 Momentum Basis**

The momentum operator is Hermitian, and so we can find a complete set of eigenstates of the momentum operator. The momentum eigenstates $`| p^{\prime} \rangle`$ satisfy

<a id="eq-5.18"></a>

```math
p | p^{\prime} \rangle = p^{\prime} \left| p^{\prime} \right\rangle , \qquad \text{(5.18)}
```

and they form an orthonormal basis with

<a id="eq-5.19"></a>

```math
\left\langle p^{\prime \prime} \middle| p^{\prime} \right\rangle = \delta \left( p^{\prime \prime} - p^{\prime} \right) . \qquad \text{(5.19)}
```

<!-- pdf2md:indent -->
The identity can then be resolved as

<a id="eq-5.20"></a>

```math
𝟙 = \int_{-\infty}^{\infty} d p^{\prime} \left| p^{\prime} \right\rangle \left\langle p^{\prime} \right| , \qquad \text{(5.20)}
```

which allows us to decompose an arbitrary state $`| \psi \rangle`$ as

<a id="eq-5.21"></a>

```math
| \psi \rangle = \int_{-\infty}^{\infty} d p^{\prime} \left| p^{\prime} \right\rangle \left\langle p^{\prime} \middle| \psi \right\rangle . \qquad \text{(5.21)}
```

<!-- pdf2md:indent -->
Analogously to the discussion of measurement of position, measurements of momentum will have

<a id="eq-5.22"></a>

```math
\text{ Prob } \left( \text{ momentum } \text{ is } \text{ between } p^{\prime} \text{ and } p^{\prime} + d p^{\prime} \right) = \left| \left\langle p^{\prime} \middle| \psi \right\rangle \right|^{2} d p^{\prime} . \qquad \text{(5.22)}
```

We similarly define the _momentum-space wavefunction_ as

<a id="eq-5.23"></a>

```math
\left\langle p^{\prime} \middle| \psi \right\rangle : = \psi \left( p^{\prime} \right) . \qquad \text{(5.23)}
```

Although we will rarely use this notation, it is worth noting that Sakurai denotes the momentum-space wavefunction as

<a id="eq-5.24"></a>

```math
\left\langle p^{\prime} \middle| \psi \right\rangle : = \phi \left( p^{\prime} \right) . \qquad \text{(5.24)}
```

<!-- pdf2md:indent -->
How are $`| p^{\prime} \rangle`$ and $`| x^{\prime} \rangle`$ related? We need to find $`\langle x^{\prime} | p^{\prime} \rangle`$. We can determine this by inserting a momentum operator:

<a id="eq-5.25"></a>

```math
- i \hbar \frac{\partial}{\partial x} \left\langle x^{\prime} \middle| p^{\prime} \right\rangle = \left\langle x^{\prime} \middle| p \middle| p^{\prime} \right\rangle = p^{\prime} \left\langle x^{\prime} \middle| p^{\prime} \right\rangle . \qquad \text{(5.25)}
```

The expression on the left-hand side is found by using the expression for the momentum operator in the position basis,since $`\langle x^{\prime} | p^{\prime} \rangle`$ is the position-space wavefunction for the state $`| p^{\prime} \rangle`$, while the expression on the right-hand side is found by having the momentum operator act on the ket $`| p^{\prime} \rangle`$. This solution to this differential equation is

<a id="eq-5.26"></a>

```math
\left\langle x^{\prime} \middle| p^{\prime} \right\rangle = Ne^{ip^{\prime} x^{\prime} / \hbar} \qquad \text{(5.26)}
```

for some normalization factor $`N`$.

<!-- pdf2md:indent -->
To fix the normalization, we use

<a id="eq-5.27"></a>

```math
\left\langle x^{\prime} \middle| x^{\prime \prime} \right\rangle = \delta \left( x^{\prime} - x^{\prime \prime} \right) , \qquad \text{(5.27)}
```

which implies

<a id="eq-5.28"></a>

```math
\int_{-\infty}^{\infty} d p^{\prime} \left\langle x^{\prime} \middle| p^{\prime} \right\rangle \left\langle p^{\prime} \middle| x^{\prime \prime} \right\rangle = \delta \left( x^{\prime} - x^{\prime \prime} \right) . \qquad \text{(5.28)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec5.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 24]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p25" href="pdf/MIT8_321F17_lec5.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 25]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>

The left-hand side of this equation is

<a id="eq-5.29"></a>

```math
\int_{-\infty}^{\infty} d p^{\prime} \left\langle x^{\prime} \middle| p^{\prime} \right\rangle \left\langle p^{\prime} \middle| x^{\prime \prime} \right\rangle = | N |^{2} \int_{-\infty}^{\infty} d p^{\prime} e^{ip^{\prime} ( x^{\prime} - x^{\prime \prime} ) / \hbar} = 2 \pi \hbar | N |^{2} \delta \left( x^{\prime} - x^{\prime \prime} \right) , \qquad \text{(5.29)}
```

which must equal the right-hand side,

<a id="eq-5.30"></a>

```math
2 \pi \hbar | N |^{2} \delta \left( x^{\prime} - x^{\prime \prime} \right) = \delta \left( x^{\prime} - x^{\prime \prime} \right) . \qquad \text{(5.30)}
```

This only fixes the modulus of $`N`$, but by convention we choose $`N`$ to be real and positive, so that we have

<a id="eq-5.31"></a>

```math
N = \frac{1}{\sqrt{2 \pi \hbar}} . \qquad \text{(5.31)}
```

<!-- pdf2md:indent -->
This finally gives us

<a id="eq-5.32"></a>

```math
\left\langle x^{\prime} \middle| p^{\prime} \right\rangle = \frac{1}{\sqrt{2 \pi \hbar}} e^{ip^{\prime} x^{\prime} / \hbar} . \qquad \text{(5.32)}
```

This allows us to relate the wavefunctions $`\langle x^{\prime} | \psi \rangle`$ and $`\langle p^{\prime} | \psi \rangle`$ in the position and momentum bases. By inserting the identity, we can write

<a id="eq-5.33"></a>

```math
\left\langle x^{\prime} \middle| \psi \right\rangle = \int_{-\infty}^{\infty} d p^{\prime} \left\langle x^{\prime} \middle| p^{\prime} \right\rangle \left\langle p^{\prime} \middle| \psi \right\rangle = \int_{-\infty}^{\infty} \frac{d p^{\prime}}{\sqrt{2 \pi \hbar}} e^{ip^{\prime} x^{\prime} / \hbar} \left\langle p^{\prime} \middle| \psi \right\rangle . \qquad \text{(5.33)}
```

Thus, we see that the momentum-space wavefunction is related to the position space wavefunction by the Fourier transform. We similarly have

<a id="eq-5.34"></a>

```math
\langle p^{\prime} | \psi \rangle = \int \frac{d x^{\prime}}{\sqrt{2 \pi \hbar}} e^{- ip^{\prime} x^{\prime} / \hbar} \langle x^{\prime} | \psi \rangle . \qquad \text{(5.34)}
```

<a id="03-5-3-normalization-of-position-and-momentum-eigenstates"></a>

## 5.3 Normalization of Position and Momentum Eigenstates

What is the wavefunction corresponding to the position eigenstate $`| x^{\prime} \rangle`$? We have

<a id="eq-5.35"></a>

```math
\left\langle x^{\prime \prime} \middle| x^{\prime} \right\rangle = \delta \left( x^{\prime \prime} - x^{\prime} \right) . \qquad \text{(5.35)}
```

This is not a square-integrable function, and so it is not actually an element of the Hilbert space, but we can nonetheless build all square-integrable functions out of the position states. Similarly, the momentum eigenstates are not elements of the Hilbert space, but can be used to decompose any square-integrable function.

<!-- pdf2md:indent -->
How can we make this mathematically precise? We do this by changing the problem, and stating that our actual problem of interest is well-approximated by the new problem. The states $`| x^{\prime} \rangle`$ and $`| p^{\prime} \rangle`$ are not normalizable, and so we will change the problem to introduce normalizable states. We do this by assuming that our particle is moving in some finite-size space, and then take the finite size to infinity at the end of the problem.

<!-- pdf2md:indent -->
For example, we can define momentum states by putting our particle in a large box of size $`L`$ with periodic boundary conditions,

<a id="eq-5.36"></a>

```math
e^{ip^{\prime} ( x^{\prime} + L ) / \hbar} = e^{ip^{\prime} x^{\prime} / \hbar} . \qquad \text{(5.36)}
```

This implies that

<a id="eq-5.37"></a>

```math
p^{\prime} L = 2 \pi n, \quad n \in \mathbb{Z} . \qquad \text{(5.37)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec5.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 25]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p26" href="pdf/MIT8_321F17_lec5.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 26]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>

We now have discrete momenta, and a countable basis of momentum eigenstates. For finite $`L`$, we require that

<a id="eq-5.38"></a>

```math
\int_{0}^{L} d x^{\prime} \left| \left\langle x^{\prime} \middle| p^{\prime} \right\rangle \right|^{2} = 1 , \qquad \text{(5.38)}
```

which normalizes the momentum eigenstates:

<a id="eq-5.39"></a>

```math
\left\langle x^{\prime} \middle| p^{\prime} \right\rangle = \frac{1}{\sqrt{L}} e^{ip^{\prime} x^{\prime} / \hbar} . \qquad \text{(5.39)}
```

<a id="04-5-4-the-uncertainty-principle"></a>

## 5.4 The Uncertainty Principle

The uncertainty relation tells us that if the position-space wavefunction $`\psi ( x^{\prime} )`$ has a shape with some width $`\ell`$, then the momentum-space wavefunction $`\phi ( p^{\prime} )`$ will have a shape with some width of order $`\hbar /\ell`$, as seen in Figure 1.

![Figure 1 (p. 26)](images/MIT8_321F17_lec5-fig-p005-1.png)

_Figure 1 (p. 26)_

Figure 1: Example position-space and momentum-space wavefunctions that are related by the Fourier transform. The uncertainty relation tells us that their widths will be roughly reciprocal to one another.

**5.4.1 Minimum Uncertainty States**

For what wavefunction is the uncertainty relation $`\Delta x \Delta p \geq \tfrac{\hbar}{2}`$ saturated? The answer is a simple Gaussian,

<a id="eq-5.40"></a>

<!-- pdf2md:fix \psi ( x^{\prime} ) = Ae^{- \tfrac{x \prime 2}{2 w}} . \qquad \text{(5.40)} -->

```math
\psi ( x^{\prime} ) = Ae^{- \tfrac{x^{\prime 2}}{2 w}} . \qquad \text{(5.40)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** In the exponent, x′² had come out as “x ′ 2” on one line.

You will prove this in the homework.

<a id="05-5-5-momentum-and-translation"></a>

## 5.5 Momentum and Translation

We will now use the momentum operator $`p`$ to define a unitary operator

<a id="eq-5.41"></a>

```math
T ( a ) = e^{- iap/ \hbar} , \quad a \in \mathbb{R} . \qquad \text{(5.41)}
```

This operator is unitary because $`p`$ is Hermitian:

<a id="eq-5.42"></a>

```math
( T ( a ) )^{\dagger} = e^{iap/ \hbar} = ( T ( a ) )^{- 1} . \qquad \text{(5.42)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec5.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 26]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p27" href="pdf/MIT8_321F17_lec5.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 27]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
The operator exponential used here can be defined using the series expansion,

<a id="eq-5.43"></a>

```math
T ( a ) = e^{- iap/ \hbar} = \sum_{n = 0}^{\infty} \frac{( - ia/ \hbar )^{n} p^{n}}{n !} . \qquad \text{(5.43)}
```

Note that this definition can only make sense when acting on a Hilbert space.

<!-- pdf2md:indent -->
We can see that this operator satisfies the following properties:

```math
1 . T^{- 1} ( a ) = T ( - a )
```

```math
2 . T ( a^{\prime} ) T ( a^{\prime \prime} ) = T ( a^{\prime} + a^{\prime \prime} )
```

```math
3 . T ( a ) xT^{- 1} ( a ) = x - a
```

Let’s prove the final property.

<a id="proof-1"></a>_Proof._ Define

<a id="eq-5.44"></a>

```math
F ( a ) = T ( a ) xT^{- 1} ( a ) = e^{- ipa/ \hbar} xe^{ipa/ \hbar} . \qquad \text{(5.44)}
```

The trick to the proof will be to compute the derivative of this quantity with respect to $`a`$:

<a id="eq-5.45"></a>

```math
\begin{aligned} \frac{d F}{d a} &= \frac{i}{\hbar} \left( e^{- ipa/ \hbar} ( - px ) e^{ipa/ \hbar} + e^{- ipa/ \hbar} xpe^{ipa/ \hbar} \right) \\ &= \frac{i}{\hbar} e^{- ipa/ \hbar} [ x,p,e ]^{ipa/ \hbar} \\ &= \frac{i}{\hbar} e^{- ipa/ \hbar} i \hbar e^{ipa/ \hbar} \\ &= - 1 . \end{aligned} \qquad \text{(5.45)}
```

We can then integrate this equation to find

<a id="eq-5.46"></a>

```math
F ( a ) = F ( 0 ) - a. \qquad \text{(5.46)}
```

Because $`F ( 0 ) = x`$, this completes the proof.

<!-- pdf2md:indent -->
For this reason, we will call $`T ( a )`$ the _translation operator_. What happens to a state $`| \psi \rangle`$ under the action of this operator? We know that

<a id="eq-5.47"></a>

```math
T ( a ) xT^{- 1} ( a ) \left| x^{\prime} \right\rangle = ( x - a ) | x^{\prime} \rangle = \left( x^{\prime} - a \right) \left| x^{\prime} \right\rangle . \qquad \text{(5.47)}
```

By applying $`T^{- 1} ( a )`$ to each side of this equation, we find

<a id="eq-5.48"></a>

```math
xT^{- 1} ( a ) | x^{\prime} \rangle = \left( x^{\prime} - a \right) T^{- 1} ( a ) \left| x^{\prime} \right\rangle , \qquad \text{(5.48)}
```

from which we conclude that

<a id="eq-5.49"></a>

```math
T^{- 1} ( a ) \left| x^{\prime} \right\rangle \propto | x^{\prime} - a \rangle . \qquad \text{(5.49)}
```

This operator does not change the modulus of a state because it is unitary, so we actually have

<a id="eq-5.50"></a>

```math
T^{- 1} ( a ) \left| x^{\prime} \right\rangle = \left| x^{\prime} - a \right\rangle . \qquad \text{(5.50)}
```

The effect on the wavefunction is thus

<a id="eq-5.51"></a>

```math
\left\langle x^{\prime} \middle| T ( a ) \middle| \psi \right\rangle = ( T^{- 1} ( a ) | x^{\prime} \rangle , | \psi \rangle ) = \left\langle x^{\prime} - a \middle| \psi \right\rangle = \psi \left( x^{\prime} - a \right) . \qquad \text{(5.51)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec5.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 27]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p28" href="pdf/MIT8_321F17_lec5.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 28]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>

We see that $`T ( a ) | \psi \rangle`$ has the shifted wavefunction $`\psi ( x^{\prime} - a )`$ if $`| \psi \rangle`$ has the wavefunction $`\psi ( x^{\prime} )`$. This wavefunction is shifted to the right.

<!-- pdf2md:indent -->
We have now seen that this unitary translation operator, which is a natural operator to define acting on the Hilbert space, is determined entirely be the Hermitian operator $`p`$. We could have turned this story around, by first defining the unitary translation operator and then using it to define a Hermitian operator $`p`$. In the classical limit, the operator $`p`$ found in this way has the right properties to be called a momentum. Note that any unitary operator $`U`$ can be written as $`e^{iA}`$ for some Hermitian operator $`A`$. This is the approach we will take when we discuss angular momentum later in the course: it will be defined to be the operator that, when exponentiated, rotates the quantum mechanical system.


---

[← Lecture 4 Notes](05-lecture-4-notes.md) · [Contents](00-contents.md) · [Lecture 6 Notes →](07-lecture-6-notes.md)
