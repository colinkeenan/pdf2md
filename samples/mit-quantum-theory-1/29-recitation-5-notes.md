[← Recitation 3 Notes](28-recitation-3-notes.md) · [Contents](00-contents.md) · [Problem Set 1 →](30-problem-set-1.md)

---

# Recitation 5 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p15" href="pdf/MIT8_321F17_Rec5.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 15]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-recitation-5-oct-27-2017"></a>Recitation 5 (Oct. 27, 2017)

## <a id="s-5-1-gauge-fields-as-connections"></a>5.1 Gauge Fields as Connections

Throughout this section, we will work in natural units $`\hbar = c = 1`$.

<!-- pdf2md:indent -->
Gauge symmetries play a crucial role in particle physics. As we mentioned in lecture, gauge fields (like the scalar and vector potentials of electromagnetism) allow us to describe a theory with nonlocal effects, such as the Aharanov–Bohm effect, in a local formulation.

<!-- pdf2md:indent -->
Another viewpoint is that the addition of gauge fields allows us to turn global symmetries into local ones. This approach is somewhat the reverse direction of the logic that we used in Section 12.2.3 of the lecture notes, and it draws a connection to the language of general relativity that you may have seen previously.

<!-- pdf2md:indent -->
Say we begin with a free particle. Its wavefunction $`\psi ( \boldsymbol{x} ,t )`$ obeys Schrödinger’s equation,

<a id="eq-5.1"></a>

```math
i \frac{\partial}{\partial t} \psi = \frac{( - i \nabla )^{2}}{2 m} \psi . \qquad \text{(5.1)}
```

We know that all physical quantities are invariant under global phase rotations of the wavefunction,

<a id="eq-5.2"></a>

```math
\psi \to \psi^{\prime} = e^{i\alpha} \psi . \qquad \text{(5.2)}
```

This is a global symmetry of the system.

<!-- pdf2md:indent -->
What happens if we try to make this into a local symmetry by promoting the parameter $`\alpha`$ to a function of space and time, $`\alpha ( \boldsymbol{x} ,t )`$? This is called _gauging_ the symmetry. Using

<a id="eq-5.3"></a>

```math
\psi \to \psi^{\prime} = e^{i\alpha ( \boldsymbol{x} ,t )} \psi , \qquad \text{(5.3)}
```

we can rewrite the Schrödinger equation ([5.1](#eq-5.1)) as

<a id="eq-5.4"></a>

```math
\left( i \frac{\partial}{\partial t} + \frac{\partial \alpha}{\partial t} \right) \psi^{\prime} = \frac{( - i \nabla -\nabla \alpha )^{2}}{2 m} \psi^{\prime} . \qquad \text{(5.4)}
```

We see that the transformed wave function no longer obeys the Schrödinger equation.

<!-- pdf2md:indent -->
Another way of phrasing this problem is to note that if we demand that our theory satisfy the local symmetry in Eq. ([5.3](#eq-5.3)), then ordinary derivatives are no longer well-defined. It is convenient to use the four-vector notation that you may be familiar with from relativity (we will use the +$`---`$ convention). Recall the four-gradient,

<a id="eq-5.5"></a>

```math
\partial_{\mu} = \left( \frac{\partial}{\partial t} , \nabla \right) , \quad \mu = 0 , 1 , 2 , 3 . \qquad \text{(5.5)}
```

For our purposes here, you can just think of this as a notationally convenient way to package temporal and spatial derivatives. The ordinary directional derivative of the wavefunction $`\psi`$ in the $`n^{\mu}`$ direction is

<a id="eq-5.6"></a>

```math
n^{\mu} \partial_{\mu} \psi = \lim_{\epsilon \to 0} \frac{\psi ( x^{\mu} + \epsilon n^{\mu} ) - \psi ( x^{\mu} )}{\epsilon} . \qquad \text{(5.6)}
```

We see that if we can rotate the phase of the wavefunction arbitrarily at each point in spacetime, the numerator of this expression is no longer well-defined (even up to a global phase).

<!-- pdf2md:indent -->
The solution to this problem is to define a new derivative, the _covariant derivative_ $`D_{\mu}`$. This new derivative should have the property that under the gauge transformation, it transforms such that

<a id="eq-5.7"></a>

```math
D_{\mu} \psi \to e^{i\alpha ( x )} D_{\mu} \psi . \qquad \text{(5.7)}
```

<div align="right"><a href="pdf/MIT8_321F17_Rec5.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 15]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p16" href="pdf/MIT8_321F17_Rec5.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 16]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>

Note that we are now suppressing the Lorentz indices of the coordinates, denoting $`x^{\mu}`$ simply by $`x`$, not to be confused with the spatial vector $`\boldsymbol{x}`$; we will use this notation throughout the rest of this section.

<!-- pdf2md:indent -->
In order to define the covariant derivative, we assume that we have an object $`U ( y,x )`$, called the _comparator_, that transforms under the gauge transformation as

<a id="eq-5.8"></a>

```math
U ( y,x ) \to e^{i\alpha ( y )} U ( y,x ) e^{- i\alpha ( x )} . \qquad \text{(5.8)}
```

We are interested in such an object because when it is multiplied against $`\psi ( x )`$, the product transforms as

<a id="eq-5.9"></a>

```math
U ( y,x ) \psi ( x ) \to e^{i\alpha ( y )} U ( y,x ) \psi ( x ) . \qquad \text{(5.9)}
```

That is, $`U ( y,x ) \psi ( x )`$ transforms in the same way as $`\psi ( y )`$. In a sense, $`U ( y,x )`$ parallel transports gauge transformations from $`x`$ to $`y`$. Since $`\psi ( y )`$ and $`U ( y,x ) \psi ( x )`$ transform the same way, we can now directly compare them, and their difference is well-defined. Thus, we can define the new derivative as

<a id="eq-5.10"></a>

```math
n^{\mu} D_{\mu} \psi = \lim_{\epsilon \to 0} \frac{\psi ( x + n\epsilon ) - U ( x + n\epsilon ,x ) \psi ( x )}{\epsilon} . \qquad \text{(5.10)}
```

By construction, this new derivative transforms just by an overall phase, as desired.

<!-- pdf2md:indent -->
We must still construct the comparator $`U ( y,x )`$. To define the derivative, we only need to define the comparator infinitesimally. We note that $`U ( y,x )`$ must be a phase, because the system is only invariant under arbitrary phase changes; any other transformation would change the physical properties of the system. We can expand the comparator as

<a id="eq-5.11"></a>

<!-- pdf2md:fix U ( x + n\epsilon ,x ) = 1 - i\epsilon en^{\mu} A_{\mu} ( x ) + O ( \epsilon^{2} ) , \qquad \text{(5.11)} -->

```math
U ( x + n\epsilon ,x ) = 1 - i\epsilon en^{\mu} A_{\mu} ( x ) + \mathcal{O} ( \epsilon^{2} ) , \qquad \text{(5.11)}
```
<!-- mdBun:improved by="Claude" -->

where $`e`$ is a constant and the real vector $`A_{\mu} ( x )`$ is the first derivative of $`U ( x + n\epsilon ,x )`$ (after pulling out the constant $`e`$). We now see that in order to parallel transport the gauge transformations, we must introduce a new vector field $`A_{\mu} ( x )`$, called the _gauge field_.

<!-- pdf2md:indent -->
In order for Eq. ([5.11](#eq-5.11)) to have the proper transformation properties of $`U ( y,x )`$ given in Eq. ([5.8](#eq-5.8)), we find that the gauge field must transform as

<a id="eq-5.12"></a>

```math
A_{\mu} \to A_{\mu} - \frac{1}{e} \partial_{\mu} \alpha ( x ) \qquad \text{(5.12)}
```

under the gauge transformation. Now the covariant derivative ([5.10](#eq-5.10)) can be written as

<a id="eq-5.13"></a>

```math
D_{\mu} \psi = \partial_{\mu} \psi + ieA_{\mu} \psi . \qquad \text{(5.13)}
```

We see that this does indeed yield

<a id="eq-5.14"></a>

```math
D_{\mu} \psi \to e^{i\alpha ( x )} D_{\mu} \psi . \qquad \text{(5.14)}
```

<!-- pdf2md:indent -->
Let’s unpackage the pieces of the four-vector gauge field $`A_{\mu} ( x )`$, writing it in the form

<a id="eq-5.15"></a>

```math
A^{\mu} = ( \phi , \boldsymbol{A} ) . \qquad \text{(5.15)}
```

Here, $`\phi`$ and $`\boldsymbol{A}`$ are the familiar scalar and vector potentials from electromagnetism. The gauge transformation ([5.12](#eq-5.12)) of the gauge field then tells us that these must transform as

<a id="eq-5.16"></a>

```math
\begin{aligned} \phi \to \phi^{\prime} &= \phi - \frac{1}{e} \frac{\partial \alpha}{\partial t} , \\ \boldsymbol{A} \to \boldsymbol{A}^{\prime} &= \boldsymbol{A} + \frac{1}{e} \nabla \alpha . \end{aligned} \qquad \text{(5.16)}
```

<div align="right"><a href="pdf/MIT8_321F17_Rec5.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 16]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p17" href="pdf/MIT8_321F17_Rec5.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 17]</sup></a> <sup>Lecture 5 8.321 Quantum Theory I, Fall 2017</sup>

These match the forms of the gauge transformations we saw in lecture.

<!-- pdf2md:indent -->
Furthermore, the form of the covariant derivative ([5.13](#eq-5.13)) tells us that the ordinary temporal and spatial derivatives should be replaced by

<a id="eq-5.17"></a>

```math
\begin{aligned} & \quad \frac{\partial}{\partial t} \to \frac{\partial}{\partial t} + ie\phi , \\ & \quad \nabla \to \nabla - ie \boldsymbol{A} . \end{aligned} \qquad \text{(5.17)}
```

The proper form of the Schrödinger equation is then

<a id="eq-5.18"></a>

```math
\left( i \frac{\partial}{\partial t} - e\phi \right) \psi = \frac{( - i \nabla - e \boldsymbol{A} )^{2}}{2 m} \psi \qquad \text{(5.18)}
```

In order to achieve this form for the Schrödinger equation, we must add terms to the Hamiltonian; we find that we are able to reproduce Eq. ([5.18](#eq-5.18)) with the Hamiltonian

<a id="eq-5.19"></a>

```math
H = \frac{( \boldsymbol{p} - e \boldsymbol{A} )^{2}}{2 m} + e\phi . \qquad \text{(5.19)}
```

This is the familiar Hamiltonian for a charged particle moving in an electromagnetic field; a Legendre transform yields the corresponding Lagrangian,

<a id="eq-5.20"></a>

```math
L = \frac{1}{2} m \dot{\boldsymbol{x}}^{2} + e \boldsymbol{A} \cdot \dot{\boldsymbol{x}} - e\phi . \qquad \text{(5.20)}
```

<!-- pdf2md:indent -->
We see that by taking this perspective, we were able to derive the Lagrangian for a charged particle moving in an electromagnetic field; this form was necessary in order to promote the global symmetry under phase rotations to a local one. The relation of gauge symmetries to general relativity (which is, after all, where these symmetries got the name “gauge”) also becomes clear from this viewpoint: the comparator $`U ( y,x )`$ is the _parallel transport_ necessary to relate the wavefunction at two different points of spacetime, and $`A_{\mu}`$ is the corresponding _connection_ (similar to the Levi–Civita connection). Just as in general relativity, the covariant derivative $`D_{\mu}`$ contains a term with the ordinary derivative and a term with the connection. In this language, the field strength tensor $`F_{\mu \nu}`$ is the _curvature_ corresponding to the connection $`A_{\mu}`$, analogous to the Riemann curvature tensor $`R^{\rho}{}_{\sigma \mu \nu}`$ of general relativity. The formal mathematical structure underlying these concepts, both in electromagnetism and in general relativity, is called a _fiber bundle_.


---

[← Recitation 3 Notes](28-recitation-3-notes.md) · [Contents](00-contents.md) · [Problem Set 1 →](30-problem-set-1.md)
