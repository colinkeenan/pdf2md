[← Lecture 11 Notes](12-lecture-11-notes.md) · [Contents](00-contents.md) · [Lecture 13 Notes →](14-lecture-13-notes.md)

---

# Lecture 12 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p59" href="pdf/MIT8_321F17_lec12.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 59]</sup></a> <sup>Lecture 12 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-12-oct-23-2017"></a>Lecture 12 (Oct. 23, 2017)

<a id="01-12-1-stationary-phase-approximation"></a>

## 12.1 Stationary Phase Approximation

Consider an integral of the form

<a id="eq-12.1"></a>

```math
\int d xe^{i\lambda f ( x )} , \qquad \text{(12.1)}
```

with $`\lambda`$ large and $`f ( x )`$ real. Can we use the largeness of $`\lambda`$ in order to help evaluate or approximate the integral? Let $`f ( x )`$ have an extremum at $`x = x_{0}`$. The claim is that the integral will be dominated by the region around $`x_{0}`$. In most regions of integration, the complex exponential oscillates rapidly as a function of $`x`$, and so the integral over any range will sum many phases that cancel out. The region around $`x_{0}`$, however, varies slowly, because $`f ( x )`$ achieves an extremum at $`x_{0}`$. We thus expect that the integral is dominated by $`x`$ near $`x_{0}`$ (or, in general, near all $`x_{0}`$ for which $`f ( x )`$ achieves an extremum).

<!-- pdf2md:indent -->
More precisely, near $`x_{0}`$, we can write

<a id="eq-12.2"></a>

```math
f(x) \approx f(x_0) + \frac{1}{2}f''(x_0)(x - x_0)^2 + \cdots, \qquad \text{(12.2)}
```

where the first-order term vanishes because $`f ( x )`$ has an extremum at $`x_{0}`$. We can then write

<a id="eq-12.3"></a>

```math
\int d xe^{i\lambda f ( x )} \approx e^{i\lambda f ( x_{0} )} \int d ( \delta x ) e^{i\lambda f^{\prime \prime} ( x_{0} ) ( \delta x )^{2} / 2 + \cdots} . \qquad \text{(12.3)}
```

If we assume that $`\delta x`$ is small, we can drop the higher order terms in the exponential. However, we can then extend the limits of integration over $`\delta x`$ to $`\pm \infty`$, because the largeness of $`\lambda`$ leads to rapid oscillation for large $`\delta x`$, giving cancellation of the exponentials. This yields

<a id="eq-12.4"></a>

<!-- pdf2md:fix \begin{aligned} & \quad \int d xe^{i\lambda f ( x )} \approx e^{i\lambda f ( x_{0} )} \int_{-\infty}^{\infty} d ( \delta x ) e^{i\lambda f^{\prime \prime} ( x_{0} ) ( \delta x )^{2} / 2} \\ &= e^{i\lambda f ( x )} \sqrt{\frac{2 \pi i}{\lambda f^{\prime \prime} ( x_{0} )}} \left( 1 + O \left( \lambda^{- 2} \right) \right) . \end{aligned} \qquad \text{(12.4)} -->

```math
\begin{aligned} & \quad \int d xe^{i\lambda f ( x )} \approx e^{i\lambda f ( x_{0} )} \int_{-\infty}^{\infty} d ( \delta x ) e^{i\lambda f^{\prime \prime} ( x_{0} ) ( \delta x )^{2} / 2} \\ &= e^{i\lambda f ( x )} \sqrt{\frac{2 \pi i}{\lambda f^{\prime \prime} ( x_{0} )}} \left( 1 + \mathcal{O} \left( \lambda^{- 2} \right) \right) . \end{aligned} \qquad \text{(12.4)}
```
<!-- mdBun:improved by="Claude" -->

<!-- pdf2md:indent -->
We can generalize this to multidimensional integrals, and even path integrals. We thus similarly expect that

<a id="eq-12.5"></a>

```math
\int [ \mathcal{D} x ] e^{iS [ x ( t ) ] / \hbar} \qquad \text{(12.5)}
```

is dominated by $`x ( t ) = x_{\text{ cl }} ( t )`$, the classical path, where

<a id="eq-12.6"></a>

```math
\frac{\delta S}{\delta x} \Bigg|_{x_{\text{ cl }}} = 0 , \qquad \text{(12.6)}
```

when $`\hbar \to 0`$. Then we get

<a id="eq-12.7"></a>

```math
K ( x_{f} ,t_{f} ; x_{i} ,t_{i} ) \sim e^{iS [ x_{\text{ cl }} ( t ) ] / \hbar} . \qquad \text{(12.7)}
```

Note that this not only gives us the classical limit, but also gives us interference effects in the near-classical limit: if there are multiple possible classical paths, then in the near-classical limit, these paths can exhibit interference with one another.

<a id="02-12-2-quantum-particles-in-electromagnetic-fields"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p60" href="pdf/MIT8_321F17_lec12.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 60]</sup></a> <sup>Lecture 12 8.321 Quantum Theory I, Fall 2017</sup>

## 12.2 Quantum Particles in Electromagnetic fields

We now discuss the motion of quantum particles in electromagnetic fields. In general, we should assume that every system is quantum mechanical. However, here we will be using a semiclassical approach, in which we will consider a classical background electromagnetic field with quantum particles moving in it. There are many phenomena which require the quantization of the electric field as well as the particles moving in it, but we will not discuss such phenomena here.

**12.2.1 Constant Potentials**

We start with a potential $`V`$. If we change the potential by $`V \to V + V_{0}`$, this is a shift in the overall energy, and should have no effect on the particle motion. Classically, this is true because particles move due to forces, not potentials. The force is computed by taking the gradient of the potential, which will not be effected by the shift. In quantum mechanics, the shift in the potential results in an extra phase under time evolution,

<a id="eq-12.8"></a>

```math
| \psi ( t ) \rangle \to e^{- iV_{0} t/ \hbar} | \psi ( t ) \rangle . \qquad \text{(12.8)}
```

Thus, the shift serves to change the phase of the wavefunction at each time step. We know that such an overall phase shift is not observable.

<!-- pdf2md:indent -->
However, if we change the potential by a constant shift in one region of space but not in another, then we do expect to see an observable effect. Quantum mechanically, we can interfere particles that have traveled through this region with those that have not.

<!-- pdf2md:indent -->
Imagine that we have a beam of particles being emitted from a source $`A`$, and two metallic cages that the beam could pass through, before passing to a detector at $`B`$. Assume that the potential is $`V_{1}`$ in the bottom cage and $`V_{2}`$ in the top cage, both constant. The potential is constant within each cage, and so the particles passing through either cage experience no forces. Quantum mechanically, there is nevertheless a difference in the phase factor accumulated while passing through the two different cages:

<a id="eq-12.9"></a>

```math
\phi_{2} - \phi_{1} = \frac{1}{\hbar} \int_{t_{i}}^{t_{f}} d t ( V_{2} ( t ) - V_{1} ( t ) ) . \qquad \text{(12.9)}
```

Let us assume that the two metallic cages are completely identical other than the described potential difference, and that $`A`$ and $`B`$ are arranged symmetrically around the two cages. We thus expect, from symmetry, that the amplitude for a particle to travel from $`A`$ to $`B`$ would be the same through either cage in absence of the potential difference. If we let $`a`$ be the amplitude to go from $`A`$ to $`B`$ through the bottom cage in time $`t_{f} - t_{i}`$, then the amplitude to go through the top cage must be

<a id="eq-12.10"></a>

```math
ae^{- i ( \phi_{2} - \phi_{1} )} . \qquad \text{(12.10)}
```

The full amplitude to travel from $`A`$ to $`B`$ is then

<a id="eq-12.11"></a>

```math
a \left( 1 + e^{- i ( \phi_{2} - \phi_{1} )} \right) , \qquad \text{(12.11)}
```

giving a probabilit of detection ofy

<a id="eq-12.12"></a>

```math
\text{ Prob } ( A \to B ) = 2 | a |^{2} ( 1 + \cos ( \phi_{2} - \phi_{1} ) ) . \qquad \text{(12.12)}
```

Thus, the constant potential difference between the two cages changes physical observables; this is a purely quantum mechanical effect, as the particles experienced no forces during this experiment (neglecting the small forces when entering and exiting the regions of shifted potential). Note that in the limit of $`\hbar \to 0`$, the phase difference ([12.9](#eq-12.9)) oscillates very rapidly. When averaged over any nonzero time interval, these rapidly oscillating phases cancel out, so the interference effects will disappear, as we expect in the classical limit.

<div align="right"><a href="pdf/MIT8_321F17_lec12.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 60]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p61" href="pdf/MIT8_321F17_lec12.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 61]</sup></a> <sup>Lecture 12 8.321 Quantum Theory I, Fall 2017</sup>

**12.2.2 Electromagnetic Fields**

Let us briefly review electromagnetism. We know that we can represent electric fields $`\boldsymbol{E}`$ and magnetic fields $`\boldsymbol{B}`$ through scalar and vector potentials as

<a id="eq-12.13"></a>

```math
\boldsymbol{E} = -\nabla \phi - \frac{1}{c} \frac{\partial \boldsymbol{A}}{\partial t} , \quad \boldsymbol{B} = \nabla \times \boldsymbol{A} . \qquad \text{(12.13)}
```

Note that we are using cgs units. The potentials $`\phi`$ and $`\boldsymbol{A}`$ will be extremely useful in describing the motion of quantum mechanical particles through EM fields.

<!-- pdf2md:indent -->
It is useful to introduce a more formal notation, defining the electromagnetic field strength tensor

<a id="eq-12.14"></a>

```math
F_{\mu \nu} : = \partial_{\mu} A_{\nu} - \partial_{\nu} A_{\mu} , \qquad \text{(12.14)}
```

with

<a id="eq-12.15"></a>

```math
A_{\mu} = ( \phi , \boldsymbol{A} ) , \quad ( \mu = 0 , 1 , 2 , 3 ) . \qquad \text{(12.15)}
```

The electric and magnetic fields are then given by

<a id="eq-12.16"></a>

```math
F_{0 i} = - F_{i 0} = - E_{i} , \quad F_{ij} = \epsilon_{ijk} B_{k} . \qquad \text{(12.16)}
```

The four-vector potential $`A_{\mu}`$ is redundant: the gauge transformation

<a id="eq-12.17"></a>

```math
A_{\mu} \to A_{\mu} + \partial_{\mu} A \qquad \text{(12.17)}
```

leaves the field strength $`F_{\mu \nu}`$ invariant, which means the electric and magnetic fields are unchanged. The field strength tensor is the real physical quantity, and all of the redundant values of $`A_{\mu}`$ that yield the same field strength tensor describe the same physics.

<!-- pdf2md:indent -->
For a charged particle in an electromagnetic field, the Lagrangian is

<a id="eq-12.18"></a>

```math
L = \frac{1}{2} m \dot{\boldsymbol{x}}^{2} + \frac{e}{c} \boldsymbol{A} \cdot \dot{\boldsymbol{x}} - e\phi . \qquad \text{(12.18)}
```

In Lagrangian mechanics, which is formulated in terms of position and velocity, there is a notion of momentum as the variable conjugate to the velocity. The _canonical momentum_ is given by

<a id="eq-12.19"></a>

```math
\boldsymbol{p} : = \frac{\partial L}{\partial \dot{\boldsymbol{x}}} = m \dot{\boldsymbol{x}} + \frac{e}{c} \boldsymbol{A} . \qquad \text{(12.19)}
```

Note that the canonical momentum is _not_ gauge-invariant; it depends on the choice of gauge. Using this canonical momentum, we find that the Hamiltonian is given by

<a id="eq-12.20"></a>

```math
H = \boldsymbol{p} \cdot \frac{d \boldsymbol{x}}{d t} - L = \frac{1}{2} m \dot{\boldsymbol{x}}^{2} + e\phi . \qquad \text{(12.20)}
```

This is the expected answer; the Hamiltonian is gauge-invariant. Using the definition of the canonical momentum, we can rewrite this as

<a id="eq-12.21"></a>

```math
H = \frac{\left( \boldsymbol{p} - \tfrac{e}{c} \boldsymbol{A} \right)^{2}}{2 m} + e\phi . \qquad \text{(12.21)}
```

The main conceptual point here is that the _canonical_ momentum $`\boldsymbol{p}`$ is different from $`m \boldsymbol{v} = m \tfrac{d \boldsymbol{x}}{d t}`$ (the “kinematic” momentum) when $`\boldsymbol{A} \neq 0`$. The reason we care about the canonical momentum rather than the kinematic momentum is because it is the quantity that has $`\{ x,p \} = 1`$ (with $`\{\cdot , \cdot \}`$<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/MIT8_321F17_lec12.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 61]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p62" href="pdf/MIT8_321F17_lec12.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 62]</sup></a> <sup>Lecture 12 8.321 Quantum Theory I, Fall 2017</sup></span> the Poisson bracket), which means that it will have the proper commutator with the operator $`\boldsymbol{x}`$ when we quantize the theory.

<!-- pdf2md:indent -->
Quantum mechanically, we use the Hamiltonian ([12.21](#eq-12.21)) to discuss quantum motion, using the commutators

<a id="eq-12.22"></a>

```math
[ x_{i} ,p_{j} ] = i \hbar \delta_{ij} , \quad [ x_{i} ,x_{j} ] = [ p_{i} ,p_{j} ] = 0 . \qquad \text{(12.22)}
```

Expanding Eq. ([12.21](#eq-12.21)), we have

<a id="eq-12.23"></a>

```math
H = \frac{\boldsymbol{p}^{2}}{2 m} - \frac{e}{2 mc} ( \boldsymbol{p} \cdot \boldsymbol{A} + \boldsymbol{A} \cdot \boldsymbol{p} ) + \frac{e^{2}}{2 mc^{2}} \boldsymbol{A}^{2} + e\phi . \qquad \text{(12.23)}
```

Note that the ordering of $`\boldsymbol{p}`$ and $`\boldsymbol{A}`$ matters here, as they may not commute.

**12.2.3 Gauge Invariance in Quantum Mechanics**

The Schrödinger equation is

<a id="eq-12.24"></a>

```math
\begin{aligned} i \hbar \frac{\partial \psi}{\partial t} &= \left[ \frac{\left( \boldsymbol{p} - \tfrac{e}{c} \boldsymbol{A} \right)^{2}}{2 m} + e\phi \right] \psi \\ &= \left[ \frac{\left( - i \hbar \nabla - \tfrac{e}{c} \boldsymbol{A} \right)^{2}}{2 m} + e\phi \right] \psi . \end{aligned} \qquad \text{(12.24)}
```

How should we change the wavefunction so that the theory remains invariant under gauge transformations?

<!-- pdf2md:indent -->
Let

<a id="eq-12.25"></a>

```math
\boldsymbol{A}^{\prime} = \boldsymbol{A} + \nabla \Lambda , \quad \phi^{\prime} = \phi - \frac{1}{c} \frac{\partial \Lambda}{\partial t} , \qquad \text{(12.25)}
```

which is a gauge transformation, where $`\Lambda ( \boldsymbol{x} ,t )`$ is a scalar function. Then we have

<a id="eq-12.26"></a>

```math
\begin{aligned} i \hbar \frac{\partial \psi}{\partial t} &= \left[ \frac{\left( \boldsymbol{p} - \tfrac{e}{c} \boldsymbol{A} \right)^{2}}{2 m} + e\phi \right] \psi \\ &= \left[ \frac{\left( - i \hbar \nabla - \tfrac{e}{c} \boldsymbol{A}^{\prime} + \tfrac{e}{c} \nabla \Lambda \right)^{2}}{2 m} + e\phi^{\prime} + \frac{e}{c} \frac{\partial \Lambda}{\partial t} \right] \psi . \end{aligned} \qquad \text{(12.26)}
```

We can rearrange this equation to reach

<a id="eq-12.27"></a>

```math
\left( i \hbar \frac{\partial}{\partial t} - e\phi^{\prime} - \frac{e}{c} \frac{\partial \Lambda}{\partial t} \right) \psi = \frac{\left( - i \hbar \nabla - \tfrac{e}{c} \boldsymbol{A}^{\prime} + \tfrac{e}{c} \nabla \Lambda \right)^{2}}{2 m} \psi . \qquad \text{(12.27)}
```

We can compensate the changes from the gauge transformation by letting

<a id="eq-12.28"></a>

```math
\psi = \psi' e^{-ie\Lambda/\hbar c} \,, \qquad \text{(12.28)}
```

which leaves us with

<a id="eq-12.29"></a>

```math
\left( i \hbar \frac{\partial}{\partial t} - e\phi^{\prime} \right) \psi^{\prime} = \frac{\left( - i \hbar \nabla - \tfrac{e}{c} \boldsymbol{A}^{\prime} \right)^{2}}{2 m} \psi^{\prime} , \qquad \text{(12.29)}
```

matching the form of the Schrödinger equation in Eq. ([12.24](#eq-12.24)).

<div align="right"><a href="pdf/MIT8_321F17_lec12.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 62]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p63" href="pdf/MIT8_321F17_lec12.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 63]</sup></a> <sup>Lecture 12 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
Thus, the full gauge transformation is

<a id="eq-12.30"></a>

```math
\begin{aligned} \boldsymbol{A}^{\prime} &= \boldsymbol{A} + \nabla \Lambda , \\ \phi^{\prime} &= \phi - \frac{1}{c} \frac{\partial \Lambda}{\partial t} , \\ \psi &= \psi^{\prime} e^{- ie \Lambda / \hbar c} . \end{aligned} \qquad \text{(12.30)}
```

All observables must remain invariant under this transformation.

**12.2.4 Aharonov–Bohm Effect**

Consider a hollow cylindrical shell with a solenoid through the middle, such that there is a flux

<a id="eq-12.31"></a>

```math
\Phi = \int_{\text{ core }} \boldsymbol{B} \cdot d \boldsymbol{S} \qquad \text{(12.31)}
```

through the core, but nowhere in the shell. Suppose that some charged particles are constrained to move within the shell, where there is no magnetic field. Classically, the magnetic field does not affect the motion of the charged particles, because they experience no forces. What about in quantum mechanics?

<!-- pdf2md:indent -->
In order to formulate the quantum motion, we need to determine the vector potential $`\boldsymbol{A}`$ (note that the scalar potential is zero in this case). Even though the magnetic field is zero in the shell where the particles move, the vector potential cannot be chosen to vanish in this region. To see this, consider taking the line integral of $`\boldsymbol{A}`$ around a closed contour $`C`$ lying within the shell and enclosing the core. Using Stokes’ theorem, we see that this line integral is given by

<a id="eq-12.32"></a>

```math
\oint_{C} \boldsymbol{A} \cdot d \boldsymbol{\ell} = \int_{\Sigma} ( \nabla \times \boldsymbol{A} ) \cdot d \boldsymbol{S} = \int_{\Sigma} \boldsymbol{B} \cdot d \boldsymbol{S} = \Phi , \qquad \text{(12.32)}
```

where $`\Sigma`$ is the area bounded by the contour $`C`$, i.e., $`C = \partial \Sigma`$. Because there is nonzero flux through the core, this integral cannot be zero. Thus, we cannot set $`\boldsymbol{A}`$ to zero everywhere in the shell.


---

[← Lecture 11 Notes](12-lecture-11-notes.md) · [Contents](00-contents.md) · [Lecture 13 Notes →](14-lecture-13-notes.md)
