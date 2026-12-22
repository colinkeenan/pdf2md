[← Problem Set 9 Solutions](56-problem-set-9-solutions.md) · [Contents](00-contents.md) · [Problem Set 10 Solutions →](58-problem-set-10-solutions.md)

---

# Problem Set 10

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-10"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset10.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 10

Apr. 18, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 3

- Peskin & Schroeder Chap. 9.5

- Peskin & Schroeder Chap. 4.7

<a id="notes"></a>**Notes: conventions and some useful formulae**

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Conventions of $`\gamma`$ matrices:

<a id="eq-1"></a>

```math
\{ \gamma^{\mu} ,\gamma^{\nu} \} = 2 \eta^{\mu \nu} \qquad \text{(1)}
```

and

<a id="eq-2"></a>

```math
( \gamma^{\mu} )^{\dagger} = \gamma^{0} \gamma^{\mu} \gamma^{0} . \qquad \text{(2)}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>The Dirac equation has the form

<a id="eq-3"></a>

```math
( \gamma^{\mu} \partial_{\mu} - m ) \psi = 0 \qquad \text{(3)}
```

and the action is given by

<a id="eq-4"></a>

```math
S = - i \int d^{4} x \bar{\psi} ( {\partial\!\!\!/} - m ) \psi . \qquad \text{(4)}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>$`u_{s} ( \vec{k} ) e^{ik \cdot x}`$ and $`v_{s} ( \vec{k} ) e^{- ik \cdot x} , s = 1 ,`$ 2 denote respectively a basis of positive and negative energy solutions to the Dirac equation, with $`k^{2} = - m^{2}`$.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">4. </span>We normalize $`u_{s} ( \vec{k} )`$ and $`v_{s} ( \vec{k} )`$ as

<a id="eq-5"></a>

```math
\bar{u}_{r} ( \vec{k} ) u_{s} ( \vec{k} ) = 2 mi\delta_{rs} , \quad \bar{v}_{r} ( \vec{k} ) v_{s} ( \vec{k} ) = - 2 mi\delta_{rs} . \qquad \text{(5)}
```

$`u_{s} ( \vec{k} )`$ and $`v_{s} ( \vec{k} )`$ are orthogonal

<a id="eq-6"></a>

```math
\bar{u}_{r} ( \vec{k} ) v_{s} ( \vec{k} ) = 0 , \quad \bar{v}_{r} ( \vec{k} ) u_{s} ( \vec{k} ) = 0 . \qquad \text{(6)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset10.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset10.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">5. </span>With normalization (5), we have

<a id="eq-7"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) u_{s} ( \vec{k} ) = 2 E\delta_{rs} , \quad v_{r}^{\dagger} ( \vec{k} ) v_{s} ( \vec{k} ) = 2 E\delta_{rs} , \qquad \text{(7)}
```

and the orthogonal relations (6) can also be written as

<a id="eq-8"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) v_{s} ( - \vec{k} ) = 0 , \quad v_{r}^{\dagger} ( \vec{k} ) u_{s} ( - \vec{k} ) = 0 . \qquad \text{(8)}
```

These relations are valid for any choices of basis and any representation of gamma matrices once the normalizations are fixed as in (5).

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">6. </span>An operator solution $`\psi ( x )`$ to the Dirac equation can be expanded as

<a id="eq-9"></a>

```math
\psi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left[ a_{\vec{k}}^{( s )} u_{s} ( \vec{k} ) e^{ik \cdot x} + \left( c_{\vec{k}}^{( s )} \right)^{\dagger} v_{s} ( \vec{k} ) e^{- ik \cdot x} \right] . \qquad \text{(9)}
```

where the operators $`a_{\vec{k}}^{( s )} , ( a_{\vec{k}}^{( s )} )^{\dagger}`$ and $`c_{\vec{k}}^{( s )} , ( c_{\vec{k}}^{( s )} )^{\dagger}`$ satisfy the relations

<a id="eq-10"></a>

```math
\{ a_{\vec{k}}^{( r )} , ( a_{\vec{k}^{\prime}}^{( s )} )^{\dagger} \} = \{ c_{\vec{k}}^{( r )} , ( c_{\vec{k}^{\prime}}^{( s )} )^{\dagger} \} = \delta_{rs} ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}^{\prime} ) , \qquad \text{(10)}
```

<a id="eq-11"></a>

```math
\{ a_{\vec{k}}^{( r )} ,a_{\vec{k}^{\prime}}^{( s )} \} = \{ c_{\vec{k}}^{( r )} ,c_{\vec{k}^{\prime}}^{( s )} \} = 0 . \qquad \text{(11)}
```

</div>

**Problem Set 10**

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>**Chiral symmetry (15 points)**

Consider the Dirac action with $`m = 0`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that the action is invariant under transformations

<a id="eq-12"></a>

```math
\psi \to e^{i\alpha \gamma^{5}} \psi . \qquad \text{(12)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Construct the Noether current for the above symmetry.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Find how the mass term $`m \bar{\psi} \psi`$ transforms under (12). Is it invariant?

</div>

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>**Quantizing the theory of Majorana fermions (25 points)**<br>
Consider the theory of Majorana fermions discussed in Pset 9, written in terms of a two-component complex spinor $`\psi_{L}`$

<a id="eq-13"></a>

```math
\mathcal{L}_{L} = i\psi_{L}^{\dagger} \sigma^{\mu} \partial_{\mu} \psi_{L} - \frac{m}{2} ( \psi_{L}^{T} \sigma^{2} \psi_{L} + \psi_{L}^{\dagger} \sigma^{2} \psi_{L}^{*} ) . \qquad \text{(13)}
```

where $`\psi^{T}`$ denotes the transpose of $`\psi`$, and $`\sigma^{\mu} = ( 1 , \vec{\sigma} )`$.

<div align="right"><a href="pdf/mit8_323_s23_pset10.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset10.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Write down the equal time canonical quantization relations.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Write down the classical equations of motion. In momentum space a general solution can be written as

<a id="eq-14"></a>

```math
\psi_{L} ( x ) = u ( p ) e^{ip \cdot x} + v ( p ) e^{- ip \cdot x} . \qquad \text{(14)}
```

Using the above notations, write down a complete basis of solutions in the rest frame (i.e. $`\vec{p} = 0`$).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Verify the following expressions give a complete basis of solutions for general $`p`$ (below $`\bar{\sigma} = ( 1 , - \vec{\sigma} )`$)

<a id="eq-15"></a>

```math
u_{s} ( p ) = \sqrt{- p \cdot \bar{\sigma}} \zeta_{s} \qquad \text{(15)}
```

<a id="eq-16"></a>

<!-- pdf2md:fix v_{s} ( p ) = - \sqrt{- p \cdot \bar{\sigma}} \sigma^{2} \zeta_{s} \qquad \text{(16)} -->

```math
v_{s} ( p ) = - \sqrt{- p \cdot \bar{\sigma}} \sigma^{2} \zeta_{s} \qquad \text{(16)}
```

where $`\zeta_{s} ,s = \pm`$ are respectively eigenvectors of $`\sigma^{3}`$ with eigenvalues $`\pm`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Write down the mode expansion for quantum operator $`\psi_{L}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>Define the vacuum and construct the single-particle states (properly normalized). Discuss the differences between the particles in this theory and those of the Dirac theory.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>**Gaussian integrals for Grassman variables (16 points)**<br>
Show that

<a id="eq-17"></a>

```math
\int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) e^{- \theta_{i}^{*} A_{ij} \theta_{j}} = \det A \qquad \text{(17)}
```

and

<a id="eq-18"></a>

```math
\int \prod_{i = 1}^{N} ( d\theta_{i}^{*} d\theta_{i} ) \theta_{k} \theta_{l}^{*} e^{- \theta_{i}^{*} A_{ij} \theta_{j}} = \det A ( A^{- 1} )_{kl} . \qquad \text{(18)}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">4. </span>**Yukawa theory (24 points)**

Consider the Yukawa theory discussed in lecture

<a id="eq-19"></a>

```math
\mathcal{L} = - \frac{1}{2} ( \partial \phi )^{2} - \frac{1}{2} m^{2} \phi^{2} - i \bar{\psi} ( {\partial\!\!\!/} - m ) \psi - g\phi \bar{\psi} \psi . \qquad \text{(19)}
```

Denote the propagator of a $`\phi`$ particle by a dashed line and that of $`\psi`$ by a solid line (with arrow). We will call $`p`$ the particle excitation of $`\psi`$ and $`\bar{p}`$ and the anti-particle excitation of $`\psi`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Consider the process

<a id="eq-20"></a>

```math
\bar{p} + \bar{p} \to \bar{p} + \bar{p} \qquad \text{(20)}
```

Draw the lowest order Feynman diagrams and write down the corresponding scattering amplitude. Take the initial and final states have momenta and ploarizations $`( p_{1} ,s_{1} ) , ( p_{2} ,s_{2} )`$ and $`( p_{1}^{\prime} ,s_{1}^{\prime} ) , ( p_{2}^{\prime} ,s_{2}^{\prime} )`$ respectively.

<div align="right"><a href="pdf/mit8_323_s23_pset10.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset10.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Consider the process

<a id="eq-21"></a>

```math
p + \bar{p} \to \phi + \phi \qquad \text{(21)}
```

Draw the lowest order Feynman diagrams and write down the corresponding scattering amplitude. Take the initial and final states have momenta and ploarizations $`( p_{1} ,s_{1} ) , ( p_{2} ,s_{2} )`$ and $`p_{1}^{\prime} ,p_{2}^{\prime}`$ respectively.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Consider the process

<a id="eq-22"></a>

```math
p + \phi \to p + \phi \qquad \text{(22)}
```

Draw the lowest order Feynman diagrams and write down the corresponding scattering amplitude. Take the initial and final states have momenta and ploarizations $`( p_{1} ,s_{1} ) ,p_{2}`$ and $`( p_{1}^{\prime} ,s_{1}^{\prime} ) ,p_{2}^{\prime}`$ respectively.

</div>

</div>


---

[← Problem Set 9 Solutions](56-problem-set-9-solutions.md) · [Contents](00-contents.md) · [Problem Set 10 Solutions →](58-problem-set-10-solutions.md)
