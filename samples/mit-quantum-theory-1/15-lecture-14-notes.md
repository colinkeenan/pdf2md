[← Lecture 13 Notes](14-lecture-13-notes.md) · [Contents](00-contents.md) · [Lecture 15 Notes →](16-lecture-15-notes.md)

---

# Lecture 14 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p69" href="pdf/MIT8_321F17_lec14.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 69]</sup></a> <sup>Lecture 14 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-14-oct-30-2017"></a>Lecture 14 (Oct. 30, 2017)

<a id="01-14-1-magnetic-monopoles"></a>

## 14.1 Magnetic Monopoles

Last time, we considered a magnetic field with a magnetic monopole configuration, and began to approach describing the quantum mechanics of a charged particle moving in such a magnetic field. The presence of the monopole violates the condition $`\nabla \boldsymbol{B} = 0`$, which means that we cannot globally define a vector potential $`\boldsymbol{A}`$ such that $`\boldsymbol{B} = \nabla \times \boldsymbol{A}`$.

<!-- pdf2md:indent -->
We began by considering an isolated magnetic monopole of strength $`g`$ located at the origin, which gives a magnetic field

<a id="eq-14.1"></a>

```math
\boldsymbol{B} = \frac{g}{r^{2}} \hat{\boldsymbol{e}}_{r} . \qquad \text{(14.1)}
```

Consider a sphere of radius $`r`$, and a closed circular contour $`C`$ at $`\theta`$ on the sphere. The magnetic flux through the upper cap $`\Sigma_{+}`$ bounded by $`C`$ is

<a id="eq-14.2"></a>

```math
\Phi_{C} = 2 \pi g ( 1 - \cos \theta ) . \qquad \text{(14.2)}
```

If we choose

<a id="eq-14.3"></a>

```math
\boldsymbol{A} = A_{\phi} \hat{\boldsymbol{e}}_{\phi} , \qquad \text{(14.3)}
```

then we have

<a id="eq-14.4"></a>

```math
\oint_{C} \boldsymbol{A} \cdot d \boldsymbol{\ell} = 2 \pi r \sin \theta A_{\phi} = \int_{\Sigma_{+}} \boldsymbol{B} \cdot d \boldsymbol{S} = 2 \pi g ( 1 - \cos \theta ) , \qquad \text{(14.4)}
```

which gives us

<a id="eq-14.5"></a>

```math
A_{\phi} = \frac{g ( 1 - \cos \theta )}{r \sin \theta} . \qquad \text{(14.5)}
```

<!-- pdf2md:indent -->
Where is this potential well-defined? We see that it diverges at $`r = 0`$, but we expected this, because the magnetic field is divergent at $`r = 0`$. As $`\theta \to 0`$, the cosine in the numerator approaches 1 more quickly than the sine in the denominator approaches 0, so $`A_{\phi}`$ is well-defined at $`\theta = 0`$. However, it blows up at $`\theta = \pi`$. Let us rename this vector potential, as

<a id="eq-14.6"></a>

```math
A_{\phi}^{+} = \frac{g ( 1 - \cos \theta )}{r \sin \theta} . \qquad \text{(14.6)}
```

<!-- pdf2md:indent -->
In calculating this vector potential, we made the arbitrary choice to consider the magnetic flux through the upper cap bounded by $`C`$ instead of the lower cap. If we instead consider the flux through the lower cap, we would find a vector potential $`\boldsymbol{A} = A_{\phi}^{-} \hat{\boldsymbol{e}}_{\phi}`$, where

<a id="eq-14.7"></a>

```math
A_{\phi}^{-} = - \frac{g ( 1 + \cos \theta )}{r \sin \theta} . \qquad \text{(14.7)}
```

This vector potential is not well-defined at $`\theta = 0`$, but is well-defined at $`\theta = \pi`$.

<!-- pdf2md:indent -->
Thus, we cannot use $`A_{\phi}^{+}`$ at the south pole, and we cannot use $`A_{\phi}^{-}`$ at the north pole, but everywhere else we could equally well choose either expression for the vector potential. Because both of these vector potentials describe the same electromagnetic fields in these regions, they must differ by the gradient of some function. Indeed, we see that

<a id="eq-14.8"></a>

```math
\boldsymbol{A}^{+} - \boldsymbol{A}^{-} = \left( A_{\phi}^{+} - A_{\phi}^{-} \right) \hat{\boldsymbol{e}}_{\phi} = \frac{2 g}{r \sin \theta} \hat{\boldsymbol{e}}_{\phi} = 2 g \nabla \phi . \qquad \text{(14.8)}
```

Thus, as expected, these two vector potentials differ from one another by a gauge transformation.

<div align="right"><a href="pdf/MIT8_321F17_lec14.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 69]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p70" href="pdf/MIT8_321F17_lec14.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 70]</sup></a> <sup>Lecture 14 8.321 Quantum Theory I, Fall 2017</sup>

<!-- pdf2md:indent -->
We have found that, in order to describe the magnetic monopole field in terms of vector potentials, we can write $`\boldsymbol{B} = \nabla \times \boldsymbol{A}`$, where

<a id="eq-14.9"></a>

<!-- pdf2md:fix \boldsymbol{A} = \begin{cases} \boldsymbol{A}^{+} = \tfrac{g ( 1 - \cos \theta )}{r \sin \theta} \hat{\boldsymbol{e}} , & \text{ for } 0 \leq \theta < \tfrac{\pi}{2} + \epsilon , \\ \boldsymbol{A}^{-} = - \tfrac{g ( 1 + \cos \theta ) \phi}{r \sin \theta} \hat{\boldsymbol{e}}_{\phi} , & \text{ for } \tfrac{\pi}{2} - \epsilon <\theta \leq \pi , \end{cases} . \qquad \text{(14.9)} -->

```math
\boldsymbol{A} = \begin{cases} \boldsymbol{A}^{+} = \tfrac{g ( 1 - \cos \theta )}{r \sin \theta} \hat{\boldsymbol{e}}_{\phi} , & \text{for } 0 \leq \theta < \tfrac{\pi}{2} + \epsilon , \\ \boldsymbol{A}^{-} = - \tfrac{g ( 1 + \cos \theta )}{r \sin \theta} \hat{\boldsymbol{e}}_{\phi} , & \text{for } \tfrac{\pi}{2} - \epsilon < \theta \leq \pi , \end{cases} . \qquad \text{(14.9)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The two cases had come out as fractions stacked on each other, and one ê had lost its index φ.

In the region where $`\boldsymbol{A}^{+}`$ and $`\boldsymbol{A}^{-}`$ equal $`\boldsymbol{A}`$, they are well-defined. In the overlap region, the differ by a gauge transformation.

**14.1.1 QM of a Charged Particle Moving in a Magnetic Monopole Field**

Consider a particle of electric charge $`e`$. For $`0 \leq \theta < \tfrac{\pi}{2} + \epsilon`$, let the wavefunction be $`\psi^{+} ( r,\theta ,\phi )`$, and for $`\tfrac{\pi}{2} - \epsilon <\theta \leq \pi`$, let the wavefunction be $`\psi^{-} ( r,\theta ,\phi )`$. Assume that we have already determined these by solving the Schrödinger equation. In the overlap region, $`\psi^{+}`$ and $`\psi^{-}`$ must be related by a gauge transformation. We saw in a previous lecture that if we make a gauge transformation

<a id="eq-14.10"></a>

```math
\boldsymbol{A}^{+} = \boldsymbol{A}^{-} + 2 g \nabla \phi , \qquad \text{(14.10)}
```

then the wavefunction must change by

<a id="eq-14.11"></a>

```math
\psi^{+} = \psi^{-} e^{2 ieg\phi / \hbar c} . \qquad \text{(14.11)}
```

Now, we note that the wavefunctions $`\psi^{+}`$ and $`\psi^{-}`$ must be single-valued when $`\phi \to \phi + 2 \pi`$. This requires that

<a id="eq-14.12"></a>

```math
\frac{2 eg}{\hbar c} = n \in \mathbb{Z} , \qquad \text{(14.12)}
```

i.e.,

<a id="eq-14.13"></a>

```math
g = \frac{nhc}{2 \pi e} , \quad n \in \mathbb{Z} . \qquad \text{(14.13)}
```

This is the _Dirac quantization condition_: the magnetic monopole field strength must be quantized, with the quantum a function of the electric charge.

<!-- pdf2md:indent -->
We can gain intuition about this result with a vague classical analogue. Note, however, that this quantization is a purely quantum effect, and so cannot be fully explained classically. Let’s consider the charged particle moving in the field of an magnetic monopole from a classical point of view. Consider an electric monopole of strength $`e`$ and a magnetic monopole of strength $`g`$, both static, and displaced from one another by distance $`d`$ along the $`z`$-axis. We can then ask about the total angular momentum stored in the electromagnetic field; this information is contained in the Poynting vector, which is proportional to $`\boldsymbol{E} \times \boldsymbol{B}`$. Purely by symmetry, we conclude that the angular momentum must be directed along the $`z`$-axis. If we carry out the calculation, we find that the total angular momentum is independent of the distance $`d`$, and is proportional to $`eg`$. In quantum mechanics, we know that angular momentum is quantized. If we require the total angular momentum we found to be an integer multiple of $`\frac{\hbar}{2}`$, then we recover the Dirac quantization condition. Incidentally, this gives us a model of what is “spinning” in a spin-$`\frac{1}{2}`$ particle: a bound state of a bosonic magnetic monopole and a bosonic electric monopole has spin-$`\frac{1}{2}`$. The naı̈ve statistics of this bound state would be bosonic, because both the electric and magnetic monopoles are bosonic; however, the interactions between the two charges lead to a change in the statistics.

<a id="02-14-2-charged-particle-in-a-uniform-magnetic-field"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p71" href="pdf/MIT8_321F17_lec14.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 71]</sup></a> <sup>Lecture 14 8.321 Quantum Theory I, Fall 2017</sup>

## 14.2 Charged Particle in a Uniform Magnetic Field

Consider a particle of electric charge $`e`$ moving in a uniform magnetic field $`\boldsymbol{B} = B \hat{\boldsymbol{z}}`$ in three dimensions. The Hamiltonian is

<a id="eq-14.14"></a>

```math
H = \frac{\left( \boldsymbol{p} - \tfrac{e}{c} \boldsymbol{A} \right)^{2}}{2 m} . \qquad \text{(14.14)}
```

Only $`B_{z} \neq 0`$, and so we can always choose $`A_{z} = 0`$ and $`A_{x} ,A_{y}`$ independent of $`z`$. The Hamiltonian then becomes

<a id="eq-14.15"></a>

```math
H = \frac{p_{z}^{2}}{2 m} + \frac{\Pi_{x}^{2} + \Pi_{y}^{2}}{2 m} , \qquad \text{(14.15)}
```

where

<a id="eq-14.16"></a>

```math
\Pi_{x,y} = p_{x,y} - \frac{e}{c} A_{x,y} \qquad \text{(14.16)}
```

are the kinematic momenta in the $`x`$- and $`y`$-directions. Note that $`[ p_{z} ,H ] = 0`$, so we can label the eigenstates by $`p_{z}`$. We can then write the Hamiltonian in the form

<a id="eq-14.17"></a>

```math
H = \frac{p_{z}^{2}}{2 m} + H_{2 d} , \qquad \text{(14.17)}
```

with

<a id="eq-14.18"></a>

```math
H_{2 d} = \frac{\Pi_{x}^{2} + \Pi_{y}^{2}}{2 m} , \qquad \text{(14.18)}
```

and we only have to determine the spectrum of $`H_{2 d}`$.

<!-- pdf2md:indent -->
The trick is to notice that $`\Pi_{x}`$ and $`\Pi_{y}`$ have a simple commutation relation,

<a id="eq-14.19"></a>

```math
[ \Pi_{x} , \Pi_{y} ] = \left[ - i \hbar \partial_{x} - \frac{e}{c} A_{x} , - i \hbar \partial_{y} - \frac{e}{c} A_{y} \right] = \frac{eB}{c} i \hbar . \qquad \text{(14.19)}
```

Thus, these two kinematic momenta (appropriately rescaled) are canonically conjugate variables, and the Hamiltonian $`H_{2 d}`$ looks like the sum of squares of canonically conjugate variables, which is the Hamiltonian of the simple harmonic oscillator in one dimension. More precisely, let

<a id="eq-14.20"></a>

```math
X = \frac{c \Pi_{x}}{eB} , \quad P = \Pi_{y} , \qquad \text{(14.20)}
```

Then, $`[ X,P ] = i \hbar`$, and

<a id="eq-14.21"></a>

```math
H_{2 d} = \frac{P^{2}}{2 m} + \frac{1}{2 m} \left( \frac{eB}{c} \right)^{2} X^{2} = \frac{P^{2}}{2 m} + \frac{1}{2} m\omega_{c}^{2} X^{2} , \qquad \text{(14.21)}
```

with

<a id="eq-14.22"></a>

```math
\omega_{c} = \frac{eB}{mc} . \qquad \text{(14.22)}
```

This is the one-dimensional SHO Hamiltonian, with frequency $`\omega_{c}`$, known as the _cyclotron frequency_.

<!-- pdf2md:indent -->
As an aside, the classical motion of a charged particle a uniform magnetic field is described by circular orbits in a plane orthogonal to the magnetic field. Matching the centrifugal force with the force from the magnetic field, we have

<a id="eq-14.23"></a>

```math
\frac{mv^{2}}{R} = \frac{evB}{c} , \qquad \text{(14.23)}
```

which gives a radius of

<a id="eq-14.24"></a>

```math
R = \frac{mvc}{eB} , \qquad \text{(14.24)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec14.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 71]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p72" href="pdf/MIT8_321F17_lec14.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 72]</sup></a> <sup>Lecture 14 8.321 Quantum Theory I, Fall 2017</sup>

known as the _cyclotron radius_. The time period of the orbit is

<a id="eq-14.25"></a>

```math
T = \frac{2 \pi R}{v} = \frac{2 \pi}{\omega_{c}} , \qquad \text{(14.25)}
```

with $`\omega_{c}`$ the cyclotron frequency. This is the classical origin of the cyclotron frequency.

<!-- pdf2md:indent -->
Now, we have the Hamiltonian

<a id="eq-14.26"></a>

```math
H_{2 d} = \frac{P^{2}}{2 m} + \frac{1}{2} m\omega_{c}^{2} X^{2} \qquad \text{(14.26)}
```

with $`[ X,P ] = i \hbar`$. We can immediately conclude that the energy levels are

<a id="eq-14.27"></a>

```math
E_{n}^{( 2 d )} = \hbar \omega \left( n + \frac{1}{2} \right) . \qquad \text{(14.27)}
```

The three-dimensional energy levels of the full Hamiltonian $`H`$ are then

<a id="eq-14.28"></a>

```math
E_{n}^{( 3 d )} ( p_{z} ) = \frac{p_{z}^{2}}{2 m} + \hbar \omega \left( n + \frac{1}{2} \right) . \qquad \text{(14.28)}
```

However, we are not done, because we do not know the degeneracies of these energy levels. We will find that the spectrum is highly degenerate.

**14.2.1 Degeneracy**

Why is there degeneracy in the spectrum? One way to understand the degeneracy is to notice that we can define new coordinates in the problem,

<a id="eq-14.29"></a>

```math
R_{x} : = x + \frac{c}{eB} \Pi_{y} , \quad R_{y} : = y - \frac{c}{eB} \Pi_{x} . \qquad \text{(14.29)}
```

Note that $`[ R_{x} ,R_{y} ] = - \tfrac{c}{eB} i \hbar`$. Thus, $`R_{x}`$ and $`R_{y}`$ are canonically conjugate up to a multiplicative factor. Furthermore, we note that

<a id="eq-14.30"></a>

```math
\begin{aligned} [ R_{x} , \Pi_{x} ] &= [ x, \Pi_{x} ] + \frac{c}{eB} [ \Pi_{y} , \Pi_{x} ] \\ &= i \hbar - \frac{c}{eB} \left( \frac{eB}{c} i \hbar \right) \\ &= 0 . \end{aligned} \qquad \text{(14.30)}
```

Similarly, we find that $`[ R_{x} , \Pi_{y} ] = 0`$, and more generally,

<a id="eq-14.31"></a>

```math
[ R_{i} , \Pi_{j} ] = 0 . \qquad \text{(14.31)}
```

Thus,

<a id="eq-14.32"></a>

```math
[ R_{i} ,H ] = 0 . \qquad \text{(14.32)}
```

We have two operators that each commute with the Hamiltonian, but they do not commute with one another. Recall from a previous homework that when this is the case, the Hamiltonian must be degenerate.

<!-- pdf2md:indent -->
What is the physical meaning of these coordinates $`R_{i}`$? Recall that classically, the particle undergoes circular motion in the presence of the uniform magnetic field. Classically, the vector $`\boldsymbol{R} = ( R_{x} ,R_{y} )`$ is the center of the cyclotron orbit: if $`( x,y )`$ are the time-dependent coordinates<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/MIT8_321F17_lec14.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 72]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p73" href="pdf/MIT8_321F17_lec14.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 73]</sup></a> <sup>Lecture 14 8.321 Quantum Theory I, Fall 2017</sup></span> of the particle moving in its circular orbit, and we take $`\Pi_{i} = mv_{i}`$, then $`( R_{x} ,R_{y} )`$ are the time-independent coordinates of the center of the orbit. This point is called the _guiding center_. We see that in quantum mechanics, the coordinates of the guiding center do not commute with one another in the presence of the magnetic field. The size of the cyclotron orbit will be fixed such that the magnetic flux through the orbit yields one of the quantized energies, but the location of the orbit is not fixed, which leads to the degeneracy. These degenerate energy levels are called _Landau levels_.


---

[← Lecture 13 Notes](14-lecture-13-notes.md) · [Contents](00-contents.md) · [Lecture 15 Notes →](16-lecture-15-notes.md)
