[← Lecture 8 Notes](09-lecture-8-notes.md) · [Contents](00-contents.md) · [Lecture 10 Notes →](11-lecture-10-notes.md)

---

# Lecture 9 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p48" href="pdf/MIT8_321F17_lec9.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 48]</sup></a> <sup>Lecture 9 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-9-oct-4-2017"></a>Lecture 9 (Oct. 4, 2017)

<a id="01-9-1-spin-frac12-in-an-ac-field"></a>

## 9.1 Spin-$`\frac{1}{2}`$ in an AC Field

Consider a spin-$`\frac{1}{2}`$ system in a time-dependent magnetic field. The Hamiltonian is

<a id="eq-9.1"></a>

```math
H = - \frac{ge}{2 m} \boldsymbol{S} \cdot \boldsymbol{B} ( t. ) \qquad \text{(9.1)}
```

We will consider a particular class of time-dependent magnetic fields, which we can write in the form

<a id="eq-9.2"></a>

```math
\boldsymbol{B} ( t ) = V_{0} \hat{\boldsymbol{z}} + B_{1} ( \cos ( \omega t ) \hat{\boldsymbol{x}} + \sin ( \omega t ) \hat{\boldsymbol{y}} ) . \qquad \text{(9.2)}
```

We have previously studied the case where $`B_{1} = 0`$.

In the case $`B_{1} = 0`$, there are two energy eigenstates — the spin-up and spin-down states along the $`z`$-axis — that have an energy splitting of

<a id="eq-9.3"></a>

```math
\Delta E = \left| \frac{geB_{0} \hbar}{2 m} \right| . \qquad \text{(9.3)}
```

Now that we are considering a field with nonzero $`B_{1}`$, we expect the system to be able to absorb energy from the oscillating component of the field to transition between the two energy eigenstates of the static field.

We will analyze this problem in the interaction picture. A seemingly sensible choice is to regard the $`B_{0}`$ term of the Hamiltonian to be $`H_{0}`$, the part of the Hamiltonian for which the resulting time evolution is already understood. We write

<a id="eq-9.4"></a>

```math
H = H_{0} + V ( t ) , \qquad \text{(9.4)}
```

where

<a id="eq-9.5"></a>

```math
\begin{aligned} H_{0} &= - \frac{ge}{2 m} S^{z} B, \\ V ( t ) &= - \frac{ge}{2 m} \boldsymbol{S}_{\perp} \cdot \boldsymbol{B}_{\perp} ( t ) . \end{aligned} \qquad \text{(9.5)}
```

Here, we have defined

<a id="eq-9.6"></a>

```math
\begin{aligned} \boldsymbol{S}_{\perp} : &= S^{x} \hat{\boldsymbol{x}} + S^{y} \hat{\boldsymbol{y}} , \\ \boldsymbol{B}_{\perp} : &= B_{1} ( \cos ( \omega t ) \hat{\boldsymbol{x}} + \sin ( \omega t ) \hat{\boldsymbol{y}} ) . \end{aligned} \qquad \text{(9.6)}
```

We define

<a id="eq-9.7"></a>

```math
\omega_{0} = \left| \frac{geB_{0}}{2 m} \right| , \qquad \text{(9.7)}
```

so that we have

<a id="eq-9.8"></a>

```math
H_{0} = \omega_{0} S_{z} . \qquad \text{(9.8)}
```

(Note that we are taking $`e< 0`$ so that the signs work out here.) The time-evolution operator due to this part of the Hamiltonian is

<a id="eq-9.9"></a>

```math
U_{0} ( t ) = e^{- iH_{0} t/ \hbar} . \qquad \text{(9.9)}
```

The equation of motion in the interaction picture is

<a id="eq-9.10"></a>

```math
i \hbar \frac{d}{d t} | \psi_{I} ( t ) \rangle = V_{I} ( t ) | \psi_{I} ( t ) \rangle , \qquad \text{(9.10)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec9.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 48]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p49" href="pdf/MIT8_321F17_lec9.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 49]</sup></a> <sup>Lecture 9 8.321 Quantum Theory I, Fall 2017</sup>

where

<a id="eq-9.11"></a>

```math
\begin{aligned} V_{I} ( t ) &= U_{0}^{\dagger} ( t ) V ( t ) U_{0} ( t ) \\ &= e^{i\omega_{0} S^{z} t/ \hbar} V ( t ) e^{- i\omega_{0} S^{z} t/ \hbar} \\ &= - \frac{geB_{1}}{2 m} e^{i\omega_{0} S^{z} t/ \hbar} ( S^{x} \cos ( \omega t ) + S^{y} \sin ( \omega t ) ) e^{- i\omega_{0} S^{z} t/ \hbar} . \end{aligned} \qquad \text{(9.11)}
```

Before evaluating this directly, it is convenient to define

<a id="eq-9.12"></a>

```math
S^{\pm} = S^{x} \pm iS^{y} . \qquad \text{(9.12)}
```

These are called the _ladder operators_. Note that they are Hermitian conjugates of one another. We can now compute

<a id="eq-9.13"></a>

```math
\begin{aligned} e^{i\phi \sigma^{z} / 2} S^{+} e^{- i\phi \sigma^{z} / 2} &= \left( \cos \frac{\phi}{2} + i\sigma^{z} \sin \frac{\phi}{2} \right) S^{+} \left( \cos \frac{\phi}{2} - i\sigma^{z} \sin \frac{\phi}{2} \right) \\ &= S^{+} \left( \cos \frac{\phi}{2} - i\sigma^{z} \sin \frac{\phi}{2} \right)^{2} \\ &= S^{+} ( \cos \phi - i\sigma^{z} \sin \phi ) \\ &= S^{+} e^{i\phi} . \end{aligned} \qquad \text{(9.13)}
```

Here, in the first line we have expanded the exponentials, using the fact that the Pauli matrices square to the identity. In the second line, we have used the fact that $`\sigma^{z}`$ anticommutes with both $`\sigma^{x}`$ and $`\sigma^{y}`$. Note that

<a id="eq-9.14"></a>

```math
\sigma^{x} + i\sigma^{y} = \begin{pmatrix} 0 & 1 \\ 1 & 0 \end{pmatrix} + i \begin{pmatrix} 0 & - i \\ i & 0 \end{pmatrix} = \begin{pmatrix} 0 & 2 \\ 0 & 0 \end{pmatrix} . \qquad \text{(9.14)}
```

This is why these operators are called ladder operators ($`S^{+}`$ specifically is the _raising operator_). Taking the Hermitian conjugate of Eq. ([9.13](#eq-9.13)), we have

<a id="eq-9.15"></a>

```math
e^{i\phi \sigma^{z} / 2} S^{-} e^{- i\phi \sigma^{z} / 2} = S^{-} e^{- i\phi} . \qquad \text{(9.15)}
```

Now we can return to the calculation of $`V_{I} ( t )`$. We have

<a id="eq-9.16"></a>

```math
\begin{aligned} V_{I} ( t ) &= - \frac{geB_{1}}{2 m} e^{i\omega_{0} S^{z} t/ \hbar} \left( \frac{S^{+} e^{i\omega t} + S^{-} e^{- i\omega t}}{2} \right) e^{- i\omega_{0} S^{z} t/ \hbar} \\ &= - \frac{geB_{1}}{4 m} \left( S^{+} e^{i ( \omega_{0} + \omega ) t} + S^{-} e^{- i ( \omega_{0} + \omega ) t} \right) . \end{aligned} \qquad \text{(9.16)}
```

**9.1.1 Resonant Drive**

First, let’s consider the simple case where the external frequency is $`\omega = - \omega_{0}`$. This case is called “resonant drive.” In this case, the potential in Eq. ([9.16](#eq-9.16)) simplifies to

<a id="eq-9.17"></a>

```math
V_{I} = - \frac{geB_{1}}{4 m} \left( S^{+} + S^{-} \right) = - \frac{geB_{1}}{4 m} S^{x} , \qquad \text{(9.17)}
```

which is time-independent. The interaction picture time-evolution operator is then

<a id="eq-9.18"></a>

```math
U_{\rm I}(t) = e^{i\frac{geB_1}{2m\hbar}S^x t} \,. \qquad \text{(9.18)}
```

This operator rotates states about the $`x`$-axis of spin space by an angle $`\tfrac{geB_{1}}{2 m \hbar} t`$. The frequency of rotation,

<a id="eq-9.19"></a>

```math
\omega_{R} = \left| \frac{geB_{1}}{2 m} \right| , \qquad \text{(9.19)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec9.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 49]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p50" href="pdf/MIT8_321F17_lec9.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 50]</sup></a> <sup>Lecture 9 8.321 Quantum Theory I, Fall 2017</sup>

is called the _Rabi frequency_. Note that the time-evolution operator,

<a id="eq-9.20"></a>

<!-- pdf2md:fix U_{I} ( t ) = e^{- i\omega_{R} S^{x} t/ \hbar} = e^{- i} \left( \tfrac{\omega R t}{2} \right) \sigma^{x} , \qquad \text{(9.20)} -->

```math
U_{I} ( t ) = e^{- i\omega_{R} S^{x} t/ \hbar} = e^{- i \left( \tfrac{\omega_{R} t}{2} \right) \sigma^{x}} , \qquad \text{(9.20)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The second exponent had fallen apart: the bracket and σˣ belong to it.

does not oscillate with a frequency of $`\frac{2 \pi}{\omega_{R}}`$, but rather $`\frac{4 \pi}{\omega_{R}}`$,

<a id="eq-9.21"></a>

```math
U_{I} \left( t + \frac{4 \pi}{\omega_{R}} \right) = U_{I} ( t ) . \qquad \text{(9.21)}
```

This operator has periodicity twice that of any observables in the system. What happens after a time $`\frac{2 \pi}{\omega_{R}}`$? At this time, we have

<a id="eq-9.22"></a>

```math
U_{I} \left( \frac{2 \pi}{\omega_{R}} \right) = e^{- i\pi \sigma^{x}} = - 𝟙 . \qquad \text{(9.22)}
```

Thus, any observables will oscillate at the Rabi frequency, but if we were able to measure the phase of a state, we would find that it oscillates at half the Rabi frequency.

Imagine that we start in a spin-up state, i.e.,

<a id="eq-9.23"></a>

```math
| \psi_{I} ( 0 ) \rangle \to \begin{pmatrix} 1 \\ 0 \end{pmatrix} , \qquad \text{(9.23)}
```

where the arrow indicates that we are representing the state as a vector. At time $`t`$, we then have

<a id="eq-9.24"></a>

```math
\begin{aligned} & \quad | \psi_{I} ( t ) \rangle \to e^{- i\omega_{R} t\sigma^{x} / 2} \begin{pmatrix} 1 \\ 0 \end{pmatrix} \\ &= \left( \cos \left( \frac{\omega_{R} t}{2} \right) - i\sigma^{x} \sin \left( \frac{\omega_{R} t}{2} \right) \right) \begin{pmatrix} 1 \\ 0 \end{pmatrix} \\ &= \begin{pmatrix} \cos \left( \tfrac{\omega_{R} t}{2} \right) & - i \sin \left( \tfrac{\omega_{R} t}{2} \right) \\ - i \sin \left( \tfrac{\omega_{R} t}{2} \right) & \cos \left( \tfrac{\omega_{R} t}{2} \right) \end{pmatrix} \begin{pmatrix} 1 \\ 0 \end{pmatrix} \\ &= \begin{pmatrix} \cos \left( \tfrac{\omega_{R} t}{2} \right) \\ - i \sin \left( \tfrac{\omega_{R} t}{2} \right) \end{pmatrix} . \end{aligned} \qquad \text{(9.24)}
```

Thus, after a time $`t = \tfrac{\pi}{\omega_{R}}`$, we have

<a id="eq-9.25"></a>

```math
| \psi_{I} ( \pi /\omega_{R} ) \rangle \to \begin{pmatrix} 0 \\ - i \end{pmatrix} , \qquad \text{(9.25)}
```

and after a time $`t = \tfrac{2 \pi}{\omega_{R}}`$, we have

<a id="eq-9.26"></a>

```math
| \psi_{I} ( 2 \pi /\omega_{R} ) \rangle \to \begin{pmatrix} - 1 \\ 0 \end{pmatrix} , \qquad \text{(9.26)}
```

where we see that the state has picked up a phase of $`\pi`$. We find that the state oscillates; this behavior is referred to as _Rabi oscillation_.

**9.1.2 Off-Resonant Drive**

Up until now, we have been working in the case of resonant drive. What happens if we’re off resonance, i.e., $`\omega \neq - \omega_{0}`$? In this case, even though we went to the interaction picture, we still have a time-dependent Hamiltonian that we don’t know how to solve, because $`V_{I} ( t )`$ is still time-dependent. It seems like we have gained nothing.

<div align="right"><a href="pdf/MIT8_321F17_lec9.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 50]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p51" href="pdf/MIT8_321F17_lec9.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 51]</sup></a> <sup>Lecture 9 8.321 Quantum Theory I, Fall 2017</sup>

The issue is that we made a particular choice for which part of the Hamiltonian $`H`$ would be $`H_{0}`$, but this was not actually the most convenient choice. Let’s instead choose

<a id="eq-9.27"></a>

```math
H = \tilde{H}_{0} + \tilde{V} ( t ) , \qquad \text{(9.27)}
```

where

<a id="eq-9.28"></a>

```math
\begin{aligned} \tilde{H}_{0} &= \omega S^{z} , \\ \tilde{V} ( t ) &= - \gamma ( B_{\text{ eff }} S^{z} + \boldsymbol{B}_{\perp} ( t ) \cdot \boldsymbol{S}_{\perp} ) . \end{aligned} \qquad \text{(9.28)}
```

Here, we have defined

<a id="eq-9.29"></a>

```math
\begin{aligned} B_{\text{ eff }} : &= B_{0} + \frac{\omega}{\gamma} , \\ \gamma : &= \frac{ge}{2 m} . \end{aligned} \qquad \text{(9.29)}
```

Now, let’s work in the interaction picture with these choices. Going to the interaction picture is going to a rotating frame, that rotates with $`\tilde{H}_{0}`$. Previously, we went to a frame that rotated about the $`z`$-axis at frequency $`\omega_{0}`$; now we are going to a frame that rotates about the $`z`$-axis at the external frequency $`\omega`$.

We compute

<a id="eq-9.30"></a>

```math
\begin{aligned} \tilde{V}_{I} ( t ) &= \tilde{U}_{0}^{\dagger} ( t ) \tilde{V} ( t ) \tilde{U}_{0} ( t ) \\ &= e^{i\omega S^{z} t/ \hbar} \left[ - \gamma B_{\text{ eff }} S^{z} - \frac{\gamma B_{1}}{2} \left( S^{+} e^{i\omega t} + S^{-} e^{- i\omega t} \right) \right] e^{- i\omega S^{z} t/ \hbar} . \end{aligned} \qquad \text{(9.30)}
```

The first term in brackets is unaffected by the time evolution, because $`S^{z}`$ commutes with the exponentials outside the brackets. The second term in brackets, along with the time-evolution exponentials, looks exactly like the calculation we did in Eq. ([9.16](#eq-9.16)), but with the frequencies in all of the exponentials exactly matched. Thus, we find

<a id="eq-9.31"></a>

```math
\tilde{V}_{I} ( t ) = - \gamma B_{\text{ eff }} S^{z} - \gamma B_{1} S^{x} . \qquad \text{(9.31)}
```

This is time-independent, and so we now declare the problem solved. The spin precesses about the direction of

<a id="eq-9.32"></a>

```math
\tilde{\boldsymbol{B}} = ( B_{1} , 0 ,B_{\text{ eff }} ) . \qquad \text{(9.32)}
```

These are modified Rabi oscillations, with a frequency of

<a id="eq-9.33"></a>

```math
\omega_{R} = \gamma \sqrt{B_{\text{ eff }}^{2} + B_{1}^{2}} . \qquad \text{(9.33)}
```

<a id="02-9-2-path-integral-formulation-of-quantum-mechanics"></a>

## 9.2 Path Integral Formulation of Quantum Mechanics

Time evolution in the Schrödinger picture is given by

<a id="eq-9.34"></a>

```math
| \psi ( t ) \rangle = \sum_{a^{\prime}} c_{a^{\prime}} ( t ) \left| a^{\prime} \right\rangle , \qquad \text{(9.34)}
```

where the $`| a^{\prime} \rangle`$ form an energy eigenbasis, and

<a id="eq-9.35"></a>

```math
c_{a^{\prime}} ( t ) = e^{- iE_{a \prime} ( t - t_{0} ) / \hbar} c_{a^{\prime}} ( t_{0} ) . \qquad \text{(9.35)}
```

We can consider these particles in position space, and define

<a id="eq-9.36"></a>

```math
u_{a^{\prime}} ( \boldsymbol{x} ) = \left\langle \boldsymbol{x} \middle| a^{\prime} \right\rangle \qquad \text{(9.36)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec9.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 51]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p52" href="pdf/MIT8_321F17_lec9.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 52]</sup></a> <sup>Lecture 9 8.321 Quantum Theory I, Fall 2017</sup>

to be the energy eigenfunctions. Then the position-space wavefunction is given by

<a id="eq-9.37"></a>

```math
\psi ( \boldsymbol{x} ,t ) = \sum_{a^{\prime}} e^{- iE_{a \prime} ( t - t_{0} ) / \hbar} c_{a^{\prime}} ( t_{0} ) u_{a^{\prime}} ( \boldsymbol{x} ) . \qquad \text{(9.37)}
```

We can rewrite this as

<a id="eq-9.38"></a>

```math
\psi ( \boldsymbol{x} ,t ) = \int_{-\infty}^{\infty} d^{d} x^{\prime} K \left( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t_{0} \right) \psi \left( \boldsymbol{x}^{\prime} ,t_{0} \right) , \qquad \text{(9.38)}
```

with

<a id="eq-9.39"></a>

```math
K \left( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t_{0} \right) = \sum_{a^{\prime}} \left\langle \boldsymbol{x} \middle| a^{\prime} \right\rangle e^{- iE_{a}^{\prime} ( t - t_{0} ) / \hbar} \left\langle a^{\prime} \middle| \boldsymbol{x}^{\prime} \right\rangle = \left\langle \boldsymbol{x} \middle| U ( t,t_{0} ) \middle| \boldsymbol{x}^{\prime} \right\rangle . \qquad \text{(9.39)}
```

The object $`K ( \boldsymbol{x} ,t ; \boldsymbol{x}^{\prime} ,t_{0} )`$ is called the _propagator_.


---

[← Lecture 8 Notes](09-lecture-8-notes.md) · [Contents](00-contents.md) · [Lecture 10 Notes →](11-lecture-10-notes.md)
