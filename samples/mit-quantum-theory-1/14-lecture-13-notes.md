[← Lecture 12 Notes](13-lecture-12-notes.md) · [Contents](00-contents.md) · [Lecture 14 Notes →](15-lecture-14-notes.md)

---

# Lecture 13 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p65" href="pdf/MIT8_321F17_lec13.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 65]</sup></a> <sup>Lecture 13 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-13-oct-25-2017"></a>Lecture 13 (Oct. 25, 2017)

<a id="01-13-1-aharonov-bohm-effect"></a>

## 13.1 Aharonov–Bohm Effect

Recall from last lecture the setup for the Aharonov–Bohm effect: we have a cylindrical shell through which runs a solenoid, producing a flux

<a id="eq-13.1"></a>

```math
\Phi = \int_{\text{ core }} \boldsymbol{B} \cdot d \boldsymbol{S} \qquad \text{(13.1)}
```

through the core of the shell. There is no magnetic field inside the cylindrical shell, only through its core. As we saw, even though the magnetic field within the shell vanishes, it is impossible to choose the vector potential $`\boldsymbol{A}`$ to vanish inside the cylindrical shell. To see why, we took a closed contour $`C`$ within the shell that enclosed the core, and noted that

<a id="eq-13.2"></a>

```math
\oint_{C} \boldsymbol{A} \cdot d \boldsymbol{\ell} = \int_{\Sigma} ( \nabla \times \boldsymbol{A} ) d \cdot \boldsymbol{S} = \int_{\Sigma} \boldsymbol{B} \cdot d \boldsymbol{S} = \Phi , \qquad \text{(13.2)}
```

where $`\Sigma`$ is the area bounded by the contour $`C`$, i.e., $`C = \partial \Sigma`$. This shows us that $`\boldsymbol{A}`$ cannot vanish everywhere within the shell.

<!-- pdf2md:indent -->
In particular, let us consider the contour $`C`$ to be a circular loop of radius $`R`$. The line integral above has contributions only from the azimuthal component of the vector potential. Thus, we should be able to produce the magnetic field coming from the solenoid by taking a vector potential of the form

<a id="eq-13.3"></a>

```math
\boldsymbol{A} = A_{\theta} \hat{\boldsymbol{e}}_{\theta} . \qquad \text{(13.3)}
```

By cylindrical symmetry, it is reasonable to take $`A_{\theta}`$ to be independent of $`\theta`$. We then have

<a id="eq-13.4"></a>

```math
\oint_{C} \boldsymbol{A} \cdot d \boldsymbol{\ell} = A_{\theta} ( 2 \pi R ) = \Phi , \qquad \text{(13.4)}
```

which yields

<a id="eq-13.5"></a>

```math
A_{\theta} = \frac{\Phi}{2 \pi R} . \qquad \text{(13.5)}
```

Thus, a vector potential that produces the desired magnetic field is

<a id="eq-13.6"></a>

```math
\boldsymbol{A} ( r ) = \frac{\phi}{2 \pi r} \hat{\boldsymbol{e}}_{\theta} , \qquad \text{(13.6)}
```

where $`r`$ is the radial cylindrical coordinate. Note that there are infinitely many vector potentials that will produce the same magnetic field, all related to one another by gauge transformations.

<!-- pdf2md:indent -->
Because we have a nonzero vector potential, there will be nontrivial quantum mechanical behavior. Thinking in terms of the propagator

<a id="eq-13.7"></a>

<!-- pdf2md:fix K ( \boldsymbol{x}_{f} ,t_{f} ; \boldsymbol{x}_{i} ,t_{i} ) = \int [ \mathcal{D} \boldsymbol{x} ] e^{iS [ \boldsymbol{x} ( t ) ] / \hbar} . \qquad \text{(13.7)} -->

```math
K ( \boldsymbol{x}_{f} ,t_{f} ; \boldsymbol{x}_{i} ,t_{i} ) = \int [ \mathcal{D} \boldsymbol{x} ] e^{iS [ \boldsymbol{x} ( t ) ] / \hbar} . \qquad \text{(13.7)}
```

The action is

<a id="eq-13.8"></a>

<!-- pdf2md:fix \begin{aligned} S [ \boldsymbol{x} ( t ) ] &= \int d tL ( \boldsymbol{x} , \dot{\boldsymbol{x}} ,t ) \\ &= \int d t \left( \frac{1}{2} m \dot{\boldsymbol{x}}^{2} + \frac{e}{c} \int \boldsymbol{A} \cdot \frac{d \boldsymbol{x}}{d t} \right) \\ &= \int d t \frac{1}{2} m \dot{\boldsymbol{x}}^{2} + \frac{e}{c} \quad d \boldsymbol{x} \cdot \boldsymbol{A} ( \boldsymbol{x} ) \\ &= S_{0} + \frac{e}{c} \int d \boldsymbol{x} \cdot \boldsymbol{A} ( \boldsymbol{x} ) , \end{aligned} \qquad \text{(13.8)} -->

```math
\begin{aligned} S [ \boldsymbol{x} ( t ) ] &= \int d tL ( \boldsymbol{x} , \dot{\boldsymbol{x}} ,t ) \\ &= \int d t \left( \frac{1}{2} m \dot{\boldsymbol{x}}^{2} + \frac{e}{c} \boldsymbol{A} \cdot \frac{d \boldsymbol{x}}{d t} \right) \\ &= \int d t \frac{1}{2} m \dot{\boldsymbol{x}}^{2} + \frac{e}{c} \int d \boldsymbol{x} \cdot \boldsymbol{A} ( \boldsymbol{x} ) \\ &= S_{0} + \frac{e}{c} \int d \boldsymbol{x} \cdot \boldsymbol{A} ( \boldsymbol{x} ) , \end{aligned} \qquad \text{(13.8)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The integral sign of the third row had gone into the second.

<div align="right"><a href="pdf/MIT8_321F17_lec13.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 65]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p66" href="pdf/MIT8_321F17_lec13.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 66]</sup></a> <sup>Lecture 13 8.321 Quantum Theory I, Fall 2017</sup>

where $`S_{0}`$ is the action without the presence of any magnetic field. Thus, the amplitude to propagate from $`( \boldsymbol{x}_{i} ,t_{i} )`$ to $`( \boldsymbol{x}_{f} ,t_{f} )`$ is equal to the amplitude with no magnetic field multiplied by the phase

<a id="eq-13.9"></a>

```math
\exp \left( \frac{ie}{\hbar c} \int_{\boldsymbol{x}_{i}}^{\boldsymbol{x}_{f}} d \boldsymbol{x} \cdot \boldsymbol{A} \right) . \qquad \text{(13.9)}
```

<!-- pdf2md:indent -->
So far this statement is general; let us now specialize to the case of the Aharonov–Bohm setup. Consider two points $`A`$ and $`B`$ distributed symmetrically around the cylindrical shell, and both lying in the same plane orthogonal to the axis of the cylindrical shell. We consider two types paths from $`A`$ to $`B`$ within this plane: those passing around the left of the cylindrical shell, and those passing around the right of the cylindrical shell. Note that our choice of a particular path around the left of the shell does not affect the phase accumulated along this path. To see this, note that we could choose two such paths and combine them to form a closed loop which encloses no magnetic flux; the closed line integral of $`\boldsymbol{A}`$ along this loop therefore vanishes, showing that the phase picked up on the two paths must be equal. In other words, for any two paths $`P_{L}`$ and $`P_{L}^{\prime}`$ passing around the left, we have

<a id="eq-13.10"></a>

```math
\int_{P_{L}} \boldsymbol{A} \cdot d \boldsymbol{x} = \int_{P_{L}^{\prime}} \boldsymbol{A} \cdot d \boldsymbol{x} . \qquad \text{(13.10)}
```

This is similarly true for the paths around the right of the shell.

<!-- pdf2md:indent -->
The amplitudes when traveling along the left and right paths $`P_{L}`$ and $`P_{R}`$ are therefore

<a id="eq-13.11"></a>

<!-- pdf2md:fix \begin{aligned} a ( P_{L} ) &= a_{0} e^{{}_{\hbar} \tfrac{ie}{c} \int_{P L} \boldsymbol{A} \cdot d \boldsymbol{x}} , \\ a ( P_{R} ) &= a_{0} e^{{}_{\hbar} \tfrac{ie}{c} \int_{P R} \boldsymbol{A} \cdot d \boldsymbol{x}} . \end{aligned} \qquad \text{(13.11)} -->

```math
\begin{aligned} a ( P_{L} ) &= a_{0} e^{\tfrac{ie}{\hbar c} \int_{P_{L}} \boldsymbol{A} \cdot d \boldsymbol{x}} , \\ a ( P_{R} ) &= a_{0} e^{\tfrac{ie}{\hbar c} \int_{P_{R}} \boldsymbol{A} \cdot d \boldsymbol{x}} . \end{aligned} \qquad \text{(13.11)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** In the exponents the ħ had left its fraction, and the L and R of the two paths were not written as indices.

If we consider the difference of the additional phase factors, we have

<a id="eq-13.12"></a>

<!-- pdf2md:fix \int_{P_{R}} \boldsymbol{A} \cdot d \boldsymbol{x} - \int_{P_{L}} \boldsymbol{A} \cdot d \boldsymbol{x} = \oint \boldsymbol{A} \cdot d \boldsymbol{x} = \Phi = 0 \not . \qquad \text{(13.12)} -->

```math
\int_{P_{R}} \boldsymbol{A} \cdot d \boldsymbol{x} - \int_{P_{L}} \boldsymbol{A} \cdot d \boldsymbol{x} = \oint \boldsymbol{A} \cdot d \boldsymbol{x} = \Phi \neq 0 . \qquad \text{(13.12)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The page has Φ ≠ 0; the stroke of ≠ had come out behind the 0, so that the line read “Φ = 0”.

The total propagator is thus

<a id="eq-13.13"></a>

<!-- pdf2md:fix \begin{aligned} K &= K_{L} e^{\tfrac{ie}{\hbar c} \int_{P L} \boldsymbol{A} \cdot d \boldsymbol{x}} + K_{R} e^{\tfrac{ie}{\hbar c} \int_{P R} \boldsymbol{A} \cdot d \boldsymbol{x}} \\ &= e \hbar^{\tfrac{ie}{c} \int_{P L} \boldsymbol{A} \cdot d \boldsymbol{x}} \left( K_{L} + K_{R} e^{ie \Phi / \hbar c} \right) . \end{aligned} \qquad \text{(13.13)} -->

```math
\begin{aligned} K &= K_{L} e^{\tfrac{ie}{\hbar c} \int_{P_{L}} \boldsymbol{A} \cdot d \boldsymbol{x}} + K_{R} e^{\tfrac{ie}{\hbar c} \int_{P_{R}} \boldsymbol{A} \cdot d \boldsymbol{x}} \\ &= e^{\tfrac{ie}{\hbar c} \int_{P_{L}} \boldsymbol{A} \cdot d \boldsymbol{x}} \left( K_{L} + K_{R} e^{ie \Phi / \hbar c} \right) . \end{aligned} \qquad \text{(13.13)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** In the second row the ħ had left the exponent’s fraction, and the L and R of the paths were not written as indices.

The probability of propagating from point $`A`$ to point $`B`$ is then

<a id="eq-13.14"></a>

```math
\text{ Prob } ( A \to B ) = | K_{L} |^{2} + | K_{R} |^{2} + 2 K_{L} K_{R} \cos \left( \frac{e \Phi}{\hbar c} \right) . \qquad \text{(13.14)}
```

This probability oscillates as a function of the flux $`\Phi`$, even though classical trajectories do not see the magnetic field. We see that this oscillation depends only on the flux $`\Phi`$, and not on our choice of gauge, as is required by gauge invariance.

<!-- pdf2md:indent -->
We have derived this effect using the path integral approach. We could have also reached this result by using the Schödinger equation. The energy levels and wavefunctions for a particle in a ring threaded by flux $`\Phi`$ are dependent on $`\Phi`$.

<!-- pdf2md:indent -->
This result leads us to the following question: the vector potential is a (redundant) mathematical construct that we use to describe the physics, but the actually physical quantities are the electromagnetic fields. How can it be the case that the vector potential makes an imprint on the physics, when we know that the vector potential by itself is not gauge invariant? To reconcile the<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/MIT8_321F17_lec13.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 66]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p67" href="pdf/MIT8_321F17_lec13.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 67]</sup></a> <sup>Lecture 13 8.321 Quantum Theory I, Fall 2017</sup></span> Aharonov–Bohm effect and the non-reality of the vector potential, we must realize that the physics of a quantum particle is sensitive not only to the local magnetic field, but also the global properties of the magnetic field. This is a departure from the classical intuition: quantum mechanics requires nonlocal effects. Formulating the theory in the way that we have, using the vector potential, allows us to define the theory only locally and find the same results. We have formulated these nonlocal effects in terms of a purely local description, but the price we pay is that there is no unique description of the formalism, because we have gauge redundancy.

<!-- pdf2md:indent -->
The same approach can be seen in quantum field theory. With quantum electrodynamics, we describe the physics of charged particles and photons. We all know that two charged particles interact via the Coulomb interaction, which is nonlocal; we can think of the introduction of photons as taming this nonlocality in the same way as the introduction of the vector potential tamed the nonlocality in the Aharonov–Bohm setup.

<a id="02-13-2-magnetic-monopoles"></a>

## 13.2 Magnetic Monopoles

Suppose that magnetic monopoles exist. This requires a modification to Gauss’s law for magnetism,

<a id="eq-13.15"></a>

```math
\nabla \cdot \boldsymbol{B} = 0 \to \nabla \cdot \boldsymbol{B} = 4 \pi \rho_{M} , \qquad \text{(13.15)}
```

where $`\rho_{M}`$ is the density of magnetic charge (as well as modifications to Faraday’s law and the Lorentz force law). A magnetic monopole is a single magnetic charge of strength $`g`$. If there is a magnetic monopole of magnetic charge $`g`$ at the origin, then

<a id="eq-13.16"></a>

```math
\boldsymbol{B} = \frac{g}{r^{2}} \hat{\boldsymbol{e}}_{r} . \qquad \text{(13.16)}
```

<!-- pdf2md:indent -->
What is the fate of a quantum mechanical particle of electric charge $`e`$ moving in the presence of a magnetic monopole? We immediately realize a problem. We typically describe the magnetic field in quantum mechanics via the vector potential, but the existence of the vector potential is predicated on the fact that the divergence of the magnetic field vanishes. In a world where magnetic monopoles exist, the magnetic field does not have a representation as the curl of a vector potential.

<!-- pdf2md:indent -->
Let’s think about this problem in the presence of a single magnetic monopole sitting at the origin. In this situation, $`\nabla \cdot \boldsymbol{B} = 0`$ everywhere except at the origin. The implication is that if we exclude the point at the origin, then we can _locally_ find a vector potential $`\boldsymbol{A}`$ such that $`\boldsymbol{B} = \nabla \times \boldsymbol{A}`$. To see more clearly why we cannot describe the magnetic field everywhere with a vector potential, consider a sphere of radius $`r`$ centered at the origin. Due to the presence of the magnetic monopole at the origin, we see that

<a id="eq-13.17"></a>

```math
\int_{\text{ sphere }} \boldsymbol{B} \cdot d \boldsymbol{S} = 4 \pi g. \qquad \text{(13.17)}
```

If we were able to write $`\boldsymbol{B} = \nabla \times \boldsymbol{A}`$ with $`\boldsymbol{A}`$ well-defined _everywhere_, then we would have

<a id="eq-13.18"></a>

```math
\int_{\text{ sphere }} \boldsymbol{B} \cdot d \boldsymbol{S} = \int \nabla \cdot \boldsymbol{B} d V = \int \nabla \cdot ( \nabla \times \boldsymbol{A} ) d V = 0 , \qquad \text{(13.18)}
```

which yields a contradiction.

<!-- pdf2md:indent -->
Consider a circle $`C`$ on the surface of the sphere at angle $`\theta`$. The circle divides the sphere into two caps; the magnetic flux through the upper cap of the sphere bounded by this circle is

<a id="eq-13.19"></a>

```math
\Phi = 2 \pi \int \frac{g}{r^{2}} r^{2} d ( \cos \theta ) = 2 \pi g ( 1 - \cos \theta ) . \qquad \text{(13.19)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec13.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 67]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p68" href="pdf/MIT8_321F17_lec13.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 68]</sup></a> <sup>Lecture 13 8.321 Quantum Theory I, Fall 2017</sup>

If there exists a vector potential

<a id="eq-13.20"></a>

```math
\boldsymbol{A} = A_{\phi} \hat{\boldsymbol{e}}_{\phi} , \qquad \text{(13.20)}
```

then

<a id="eq-13.21"></a>

```math
\oint_{C} \boldsymbol{A} \cdot d \boldsymbol{\ell} = 2 \pi r \sin \theta A_{\phi} . \qquad \text{(13.21)}
```

On the other hand,

<a id="eq-13.22"></a>

```math
\oint_{C} \boldsymbol{A} \cdot d \boldsymbol{\ell} = \int_{\Sigma} \boldsymbol{B} \cdot d \boldsymbol{S} = 2 \pi g ( 1 - \cos \theta ) , \qquad \text{(13.22)}
```

where $`\Sigma`$ is the upper cap bounded by $`C`$, i.e., $`C = \partial \Sigma`$. Thus, we have

<a id="eq-13.23"></a>

```math
A_{\phi} = \frac{g ( 1 - \cos \theta )}{r \sin \theta} . \qquad \text{(13.23)}
```

Note that this ratio is well-behaved as $`\theta \to 0`$, because the numerator goes to zero more quickly than the denominator, but the ratio blows up as $`\theta \to \pi`$.


---

[← Lecture 12 Notes](13-lecture-12-notes.md) · [Contents](00-contents.md) · [Lecture 14 Notes →](15-lecture-14-notes.md)
