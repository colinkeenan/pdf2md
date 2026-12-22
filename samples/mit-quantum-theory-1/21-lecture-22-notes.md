[← Lecture 21 Notes](20-lecture-21-notes.md) · [Contents](00-contents.md) · [Lecture 23 Notes →](22-lecture-23-notes.md)

---

# Lecture 22 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p92" href="pdf/MIT8_321F17_lec22.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 92]</sup></a> <sup>Lecture 22 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-22-nov-27-2017"></a>Lecture 22 (Nov. 27, 2017)

<a id="01-22-1-parity"></a>

## 22.1 Parity

**22.1.1 Some Standard Terminology**

When we refer to a _scalar_, we mean an observable that is invariant under rotations and even under parity. Examples include $`\boldsymbol{x}^{2}`$ and $`\boldsymbol{p}^{2}`$. There is a different type of object, called a _pseudoscalar_, that is invariant under rotations, but odd under parity. An example of a pseudoscalar is the product $`\boldsymbol{S} \cdot \boldsymbol{x}`$; this is invariant under rotations, but odd under parity because $`\boldsymbol{S}`$ is parity even and $`\boldsymbol{x}`$ is parity odd.

<!-- pdf2md:indent -->
A _vector_ is an object that transforms as a vector under rotations and is odd under parity. Examples are $`\boldsymbol{x}`$ and $`\boldsymbol{p}`$. A _pseudovector_ is an object that transforms as a vector under rotations, but is even under parity. Examples of pseudovectors are $`\boldsymbol{L} , \boldsymbol{S}`$, and $`\boldsymbol{J}`$.

**22.1.2 Wavefunctions Under Parity**

Eigenstates of parity satisfy

<a id="eq-22.1"></a>

```math
\Pi | \psi \rangle = \pm | \psi \rangle , \qquad \text{(22.1)}
```

as we know that $`\Pi`$ has eigenvalues $`\pm 1`$ only. If we take the matrix element with a position ket, then we find

<a id="eq-22.2"></a>

```math
\langle \boldsymbol{x} | \Pi | \psi \rangle = \pm \langle \boldsymbol{x} | \psi \rangle = \pm \psi ( \boldsymbol{x} ) . \qquad \text{(22.2)}
```

On the other hand, we can have the parity operator act on the position ket, giving

<a id="eq-22.3"></a>

```math
\langle \boldsymbol{x} | \Pi | \psi \rangle = \langle - \boldsymbol{x} | \psi \rangle = \psi ( - \boldsymbol{x} ) . \qquad \text{(22.3)}
```

Thus, wavefunctions of parity eigenstates satisfy

<a id="eq-22.4"></a>

```math
\psi ( - \boldsymbol{x} ) = \pm \psi ( \boldsymbol{x} ) . \qquad \text{(22.4)}
```

We refer to such wavefunctions as _even_ (+) or _odd_ $`( - )`$.

**22.1.3 Momentum and Angular Momentum**

As we have seen, $`[ \boldsymbol{p} , \Pi ] \neq 0`$. Thus, we cannot simultaneously diagonalize the momentum and parity operators, i.e., momentum eigenstates are not, in general, parity eigenstates.

<!-- pdf2md:indent -->
As an example, consider the free particle

<a id="eq-22.5"></a>

```math
H = \frac{p^{2}}{2 m} . \qquad \text{(22.5)}
```

The energy eigenstates

<a id="eq-22.6"></a>

```math
\frac{1}{\sqrt{2 \pi \hbar}} e^{ipx/ \hbar} \qquad \text{(22.6)}
```

are not parity eigenstates. However, $`[ \Pi ,H ] = 0`$, which means that we can choose energy eigenstates that are also parity eigenstates in this case. Because the two states

<a id="eq-22.7"></a>

```math
|\pm p \rangle = \frac{1}{\sqrt{2 \pi \hbar}} e^{\pm ipx/ \hbar} \qquad \text{(22.7)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec22.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 92]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p93" href="pdf/MIT8_321F17_lec22.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 93]</sup></a> <sup>Lecture 22 8.321 Quantum Theory I, Fall 2017</sup>

are degenerate, we can choose

<a id="eq-22.8"></a>

```math
|\pm_{p} \rangle = \frac{| p \rangle \pm | - p \rangle}{\sqrt{2}} \qquad \text{(22.8)}
```

as energy eigenstates. These are energy and parity eigenstates, but are not momentum eigenstates.

<!-- pdf2md:indent -->
By contrast, $`[ \boldsymbol{L} , \Pi ] = 0`$, so we can simultaneously diagonalize both orbital angular momentum and parity. Under a parity operation, the spherical angles $`( \theta ,\phi )`$ are sent to

<a id="eq-22.9"></a>

```math
( \theta ,\phi ) \to ( \pi - \theta ,\phi + \pi ) . \qquad \text{(22.9)}
```

This tells us that states with a definite angular position transform as

<a id="eq-22.10"></a>

```math
\Pi | \theta ,\phi \rangle = | \pi - \theta ,\phi + \pi \rangle . \qquad \text{(22.10)}
```

We can write the orbital angular momentum eigenstates $`| \ell ,m \rangle`$ in terms of these states using the matrix elements

<a id="eq-22.11"></a>

```math
\langle \theta ,\phi | \ell ,m \rangle : = Y_{\ell ,m} ( \theta ,\phi ) , \qquad \text{(22.11)}
```

which are known as _spherical harmonics_.

<!-- pdf2md:indent -->
The spherical harmonic $`Y_{0 , 0}`$ is a constant, meaning that

<a id="eq-22.12"></a>

```math
\Pi | \ell = 0 ,m = 0 \rangle = | \ell = 0 ,m = 0 \rangle . \qquad \text{(22.12)}
```

The $`\ell = 1`$ states transform together as a vector, i.e., as linear combinations of $`x,y,z`$. In particular, the $`\ell = 1 ,m`$ = +1 state transforms like $`x + iy`$; the $`\ell = 1 ,m = - 1`$ states transforms like $`x - iy`$; and the $`\ell = 1 ,m = 0`$ state transforms like $`z`$. Because vectors are odd under parity, this tells us that

<a id="eq-22.13"></a>

```math
\Pi | \ell = 1 ,m \rangle = -| \ell = 1 ,m \rangle , \qquad \text{(22.13)}
```

or equivalently,

<a id="eq-22.14"></a>

```math
Y_{\ell ,m} ( \pi - \theta ,\phi + \pi ) = - Y_{\ell ,m} ( \theta ,\phi ) . \qquad \text{(22.14)}
```

In general, $`Y_{\ell ,m}`$ has parity $`( - 1 )^{\ell}`$.

**22.1.4 Selection Rules**

Let $`\mathcal{O}`$ be an operator with definite parity, i.e.

<a id="eq-22.15"></a>

```math
\Pi \mathcal{O} \Pi = \lambda \mathcal{O} , \qquad \text{(22.15)}
```

with $`\lambda = \pm 1`$. Consider the matrix elements $`\langle \psi | \mathcal{O} | \psi^{\prime} \rangle`$ of this operator with two parity eigenstates $`| \psi \rangle`$ and $`| \psi^{\prime} \rangle`$, such that

<a id="eq-22.16"></a>

```math
\Pi | \psi \rangle = s | \psi \rangle , \quad \Pi | \psi^{\prime} \rangle = s^{\prime} | \psi^{\prime} \rangle , \qquad \text{(22.16)}
```

with $`s,s^{\prime} = \pm 1`$. We then have

<a id="eq-22.17"></a>

```math
\begin{aligned} \langle \psi | \mathcal{O} | \psi^{\prime} \rangle &= \langle \psi | \text{ ΠΠ } \mathcal{O} \text{ ΠΠ } | \psi^{\prime} \rangle \\ &= \lambda ss^{\prime} \langle \psi | \mathcal{O} | \psi^{\prime} \rangle , \end{aligned} \qquad \text{(22.17)}
```

where in the first step we have used $`\Pi`$<sup>2</sup> $`= \boldsymbol{𝟙}`$. This implies that $`\langle \psi | \mathcal{O} | \psi^{\prime} \rangle = 0`$ unless $`\lambda ss^{\prime} = 1`$. Thus, if $`\mathcal{O}`$ is even under parity $`( \lambda = + 1 )`$, then $`| \psi \rangle`$ and $`| \psi^{\prime} \rangle`$ must have the same parity for the matrix element to be nonzero; similarly, if $`\mathcal{O}`$ is odd under parity $`( \lambda = - 1 )`$, then $`| \psi \rangle`$ and $`| \psi^{\prime} \rangle`$ must have opposite parity for the matrix element to be nonzero. This is a selection rule.

<!-- pdf2md:indent -->
For example, $`\langle \psi | \boldsymbol{x} | \psi^{\prime} \rangle \neq 0`$ only when $`| \psi \rangle`$ and $`| \psi^{\prime} \rangle`$ have opposite parity. As a corollary, we see that the expectation value of $`\boldsymbol{x}`$ in any parity eigenstate must be zero.

<a id="02-22-2-time-reversal"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p94" href="pdf/MIT8_321F17_lec22.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 94]</sup></a> <sup>Lecture 22 8.321 Quantum Theory I, Fall 2017</sup>

## 22.2 Time Reversal

Classical physics is time-reversal invariant: Newton’s law

<a id="eq-22.18"></a>

<!-- pdf2md:fix m \boldsymbol{x} ¨ = -\nabla V ( \boldsymbol{x} ) \qquad \text{(22.18)} -->

```math
m \ddot{\boldsymbol{x}} = - \nabla V ( \boldsymbol{x} ) \qquad \text{(22.18)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The two dots stand over the x.

is invariant under $`t \to - t, \boldsymbol{x} \to \boldsymbol{x}`$. Thus, if $`\boldsymbol{x} ( t )`$ is a valid solution to Newton’s equation, then so is $`\boldsymbol{x} ( - t )`$.

<!-- pdf2md:indent -->
Consider now the Schrödinger equation,

<a id="eq-22.19"></a>

```math
i \hbar \frac{\partial \psi}{\partial t} = \left( - \frac{\hbar^{2}}{2 m} \nabla^{2} + V ( \boldsymbol{x} ) \right) \psi ( \boldsymbol{x} ,t ) . \qquad \text{(22.19)}
```

If we let $`t \to - t`$, we see that we can get a solution if we take

<a id="eq-22.20"></a>

```math
\psi ( \boldsymbol{x} ,t ) \to \psi^{*} ( \boldsymbol{x} , - t ) \qquad \text{(22.20)}
```

for some solution $`\psi ( \boldsymbol{x} ,t )`$. This suggests that we should take the time reversal operator $`\Theta`$ to be anti-unitary. (Recall that an anti-unitary operator $`A`$ can be written in the form $`A = KU`$, where $`K`$ is complex conjugation and $`U`$ is some unitary operator.) Thus, we have

<a id="eq-22.21"></a>

```math
\theta ( a | \alpha \rangle + b | \beta \rangle ) = a^{*} \theta | \alpha \rangle + b^{*} \theta | \beta \rangle \qquad \text{(22.21)}
```

for any $`a,b \in \mathbb{C}`$ and $`| \alpha \rangle , | \beta \rangle \in \mathcal{H}`$.

<!-- pdf2md:indent -->
We now consider combinations of time reversal and time translation operations. Assuming that time reversal is a symmetry, we require that

<a id="eq-22.22"></a>

```math
| \psi ( - \delta t ) \rangle = \theta | \psi ( \delta t ) \rangle , \quad | \psi ( 0 ) \rangle = \theta | \psi ( 0 ) \rangle . \qquad \text{(22.22)}
```

By using forward and backward time translations from $`t = 0`$, we see that

<a id="eq-22.23"></a>

```math
\begin{aligned} | \psi ( - \delta t ) \rangle &= \left( 1 + \frac{iH}{\hbar} \delta t \right) | \psi ( 0 ) \rangle , \\ | \psi ( \delta t ) \rangle &= \left( 1 - \frac{iH}{\hbar} \delta t \right) | \psi ( 0 ) \rangle , \end{aligned} \qquad \text{(22.23)}
```

so the statements $`| \psi ( - \delta t ) \rangle = \theta | \psi ( \delta t ) \rangle`$ and $`| \psi ( 0 ) \rangle = \theta | \psi ( 0 ) \rangle`$ imply that

<a id="eq-22.24"></a>

```math
iH\theta | \psi ( 0 ) \rangle = \theta ( - iH ) | \psi ( 0 ) \rangle . \qquad \text{(22.24)}
```

Thus, we have

<a id="eq-22.25"></a>

```math
iH\theta = \theta ( - iH ) \qquad \text{(22.25)}
```

as an operator equation. Because $`\theta`$ is anti-unitary, this tells us that $`[ H,\theta ] = 0`$, exactly as expected of a symmetry of the Hamiltonian.

<!-- pdf2md:indent -->
As usual, operators transform under time reversal as $`\mathcal{O} \to \theta \mathcal{O} \theta^{- 1}`$. An operator $`\mathcal{O}`$ is even/odd under time reversal if

<a id="eq-22.26"></a>

```math
\theta \mathcal{O} \theta^{- 1} = \pm \mathcal{O} . \qquad \text{(22.26)}
```

We require that

<a id="eq-22.27"></a>

```math
\theta \boldsymbol{x} \theta^{- 1} = \boldsymbol{x} , \quad \theta \boldsymbol{p} \theta^{- 1} = - \boldsymbol{p} . \qquad \text{(22.27)}
```

There are two ways to see that $`\boldsymbol{p}`$ must be odd under time reversal: first, we could consider the position space representation $`\boldsymbol{p} \to - i \hbar \nabla`$, and use that fact that $`\theta`$ is anti-unitary; alternatively, we<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/MIT8_321F17_lec22.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 94]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p95" href="pdf/MIT8_321F17_lec22.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 95]</sup></a> <sup>Lecture 22 8.321 Quantum Theory I, Fall 2017</sup></span> can use the fact that time reversal should preserve the commutation algebra $`[ x_{i} ,p_{j} ] = i \hbar \delta_{ij}`$, which requires that $`\boldsymbol{p}`$ be odd because $`\boldsymbol{x}`$ is even and the right-hand side contains a factor of $`i`$.

<!-- pdf2md:indent -->
Similarly, in order to preserve the commutation algebra $`[ J_{i} ,J_{j} ] = i \hbar \epsilon_{ijk} J_{k}`$, we need

<a id="eq-22.28"></a>

```math
\theta \boldsymbol{J} \theta^{- 1} = - \boldsymbol{J} , \qquad \text{(22.28)}
```

meaning that $`\boldsymbol{L} \to - \boldsymbol{L}`$ and $`\boldsymbol{S} \to - \boldsymbol{S}`$ under parity. Note that $`\boldsymbol{L}^{2} \to \boldsymbol{L}^{2}`$, so this tells us that $`\theta | \ell ,m \rangle \propto | \ell , - m \rangle`$. In particular,

<a id="eq-22.29"></a>

```math
\theta | \ell ,m \rangle = ( - 1 )^{m} | \ell , - m \rangle . \qquad \text{(22.29)}
```

Here, the phase factor $`( - 1 )^{m}`$ is a convention choice built into the definition of the spherical harmonics,

<a id="eq-22.30"></a>

```math
Y_{\ell ,m}^{*} ( \theta ,\phi ) = ( - 1 )^{m} Y_{\ell , - m} ( \theta ,\phi ) . \qquad \text{(22.30)}
```

**22.2.1 Time Reversal and Spin**

We find interesting outcomes when acting on spin-$`\frac{1}{2}`$ systems (or systems with other half-integer spin) with time reversal. The statement

<a id="eq-22.31"></a>

```math
\theta J_{z} \theta^{- 1} = - J_{z} \qquad \text{(22.31)}
```

implies for a spin-$`\frac{1}{2}`$ particle that

<a id="eq-22.32"></a>

```math
J_{z} \theta | + \rangle = - \theta J_{z} | + \rangle = - \frac{\hbar}{2} \theta | + \rangle . \qquad \text{(22.32)}
```

Thus, we see that $`\theta | + \rangle \propto | - \rangle`$. In general, there can be some phase $`\eta`$, so that

<a id="eq-22.33"></a>

```math
\theta | + \rangle = \eta | - \rangle . \qquad \text{(22.33)}
```

We can write this equation in the form

<a id="eq-22.34"></a>

```math
\theta | + \rangle = \eta e^{- i\pi S_{y} / \hbar} | + \rangle . \qquad \text{(22.34)}
```

We could have similarly chosen $`S_{x}`$ instead of $`S_{y}`$, or indeed any spin operator in the $`x,y`$-plane. Based on this statement, we write

<a id="eq-22.35"></a>

```math
\theta = \eta e^{- i\pi S_{y} / \hbar} K, \qquad \text{(22.35)}
```

where we have included $`K`$ because $`\theta`$ is anti-unitary. We then have

<a id="eq-22.36"></a>

```math
\theta | - \rangle = \eta e^{- i\pi S_{y} / \hbar} K | - \rangle = - \eta | + \rangle . \qquad \text{(22.36)}
```

<!-- pdf2md:indent -->
From this, we see that

<a id="eq-22.37"></a>

```math
\theta^{2} | + \rangle = \theta ( \eta | - \rangle ) = \eta^{*} \theta | - \rangle = -| \eta |^{2} | + \rangle = -| + \rangle , \qquad \text{(22.37)}
```

where we have used the fact that $`| \theta |^{2} = 1`$ because $`\theta`$ is purely a phase. Similarly, $`\theta^{2} | - \rangle = - | - \rangle`$. This means that

<a id="eq-22.38"></a>

```math
\theta^{2} = - \boldsymbol{𝟙} \qquad \text{(22.38)}
```

holds as an operator equation for a spin-$`\frac{1}{2}`$ system. This is true for any system with half-integer spin. There is a standard phase choice for spin-$`\frac{1}{2}`$, which is to take $`\eta = i`$, which gives

<a id="eq-22.39"></a>

```math
\theta = ie^{- i\pi S_{y} / \hbar} K. \qquad \text{(22.39)}
```


---

[← Lecture 21 Notes](20-lecture-21-notes.md) · [Contents](00-contents.md) · [Lecture 23 Notes →](22-lecture-23-notes.md)
