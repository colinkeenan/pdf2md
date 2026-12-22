[← Problem Set 3 Solutions](44-problem-set-3-solutions.md) · [Contents](00-contents.md) · [Problem Set 4 Solutions →](46-problem-set-4-solutions.md)

---

# Problem Set 4

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-4"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset04.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 4

Feb. 28, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 4.1 – 4.4

- Peskin & Schroeder Chap. 9.1–9.2

<a id="notes"></a>**Notes:**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>Here we give the definitions of various functions for a complex scalar field $`\phi`$:

<a id="eq-1"></a>

```math
\text{ Wightman function } G_{+} ( x,x^{\prime} ) = \left\langle 0 | \phi ( x ) \phi^{\dagger} ( x^{\prime} ) | 0 \right\rangle \qquad \text{(1)}
```

<a id="eq-2"></a>

```math
\text{ retarded function } G_{R} ( x,x^{\prime} ) = \theta ( t - t^{\prime} ) \Delta ( x,x^{\prime} ) \qquad \text{(2)}
```

<a id="eq-3"></a>

```math
\text{ advanced function } G_{A} ( x,x^{\prime} ) = - \theta ( t^{\prime} - t ) \Delta ( x,x^{\prime} ) \qquad \text{(3)}
```

where

<a id="eq-4"></a>

```math
\Delta ( x,x^{\prime} ) = \left\langle 0 | [ \phi ( x ) ,\phi^{\dagger} ( x^{\prime} ) ] | 0 \right\rangle \qquad \text{(4)}
```

and the Feynman function

<a id="eq-5"></a>

```math
\begin{aligned} G_{F} ( x,x^{\prime} ) &= \left\langle 0 | T\phi ( x ) \phi^{\dagger} ( x^{\prime} ) | 0 \right\rangle \\ &= \theta ( t - t^{\prime} ) \left\langle 0 | \phi ( x ) \phi^{\dagger} ( x^{\prime} ) | 0 \right\rangle + \theta ( t^{\prime} - t ) \left\langle 0 | \phi^{\dagger} ( x^{\prime} ) \phi ( x ) | 0 \right\rangle . \end{aligned} \qquad \text{(5)}
```

Note that these definitions may differ from various books by an overall factor $`i`$ or minus sign.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>The unitary quantum operator generating a spacetime translation $`y^{\mu}`$ is written as

<a id="eq-6"></a>

```math
U_{y} = e^{- iP^{\mu} y_{\mu}} = e^{iHy^{0} - iP^{i} y^{i}} , \quad P^{\mu} = ( H,P^{i} ) . \qquad \text{(6)}
```

_It should be understood that the vacuum energy is already subtracted from_ $`H`$_._ $`U_{y}`$ acts on creation and annihilation operators as

<a id="eq-7"></a>

```math
U_{y} a_{\vec{k}} U_{y}^{\dagger} = e^{- i\omega_{\vec{k}} y^{0} + ik^{i} y_{i}} a_{\vec{k}} = e^{ik \cdot y} a_{\vec{k}} , \quad U_{y} a_{\vec{k}}^{\dagger} U_{y}^{\dagger} = e^{- ik \cdot y} a_{\vec{k}}^{\dagger} . \qquad \text{(7)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset04.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset04.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>The quantum operator generating a Lorentz transformation is

<a id="eq-8"></a>

```math
U_{\Lambda} = e^{\tfrac{i}{2} \omega_{\mu \nu} M^{\mu \nu}} \qquad \text{(8)}
```

where $`\omega_{\mu \nu} = - \omega_{\nu \mu}`$ are finite constants. It acts on creation and annihilation operators as

<a id="eq-9"></a>

<!-- pdf2md:fix U_{\Lambda} a_{\vec{k}} U_{\Lambda}^{\dagger} = = \sqrt{\frac{\omega_{\Lambda \vec{k}}}{\omega_{\vec{k}}}} a_{\Lambda \vec{k}} \qquad \text{(9)} -->

```math
U_{\Lambda} a_{\vec{k}} U_{\Lambda}^{\dagger} = \sqrt{\frac{\omega_{\Lambda \vec{k}}}{\omega_{\vec{k}}}} a_{\Lambda \vec{k}} \qquad \text{(9)}
```
<!-- mdBun:improved by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The PDF prints the equals sign twice here; one is left out (this improves on the PDF).

<a id="eq-10"></a>

<!-- pdf2md:fix U_{\Lambda} a_{\vec{k}}^{\dagger} U_{\Lambda}^{\dagger} = = \sqrt{\frac{\omega_{\Lambda \vec{k}}}{\omega_{\vec{k}}}} a_{\Lambda \vec{k}}^{\dagger} . \qquad \text{(10)} -->

```math
U_{\Lambda} a_{\vec{k}}^{\dagger} U_{\Lambda}^{\dagger} = \sqrt{\frac{\omega_{\Lambda \vec{k}}}{\omega_{\vec{k}}}} a_{\Lambda \vec{k}}^{\dagger} . \qquad \text{(10)}
```
<!-- mdBun:improved by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The PDF prints the equals sign twice here; one is left out (this improves on the PDF).

</div>

**Problem Set 4**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**Properties of Wightman and Feynman functions (20 points)**

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>For a free scalar field theory, using (9) and (10), show that

<a id="eq-11"></a>

```math
U_{\Lambda} \phi ( x ) U_{\Lambda}^{\dagger} = \phi ( \Lambda x ) . \qquad \text{(11)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Now in all the subsequent parts, let us consider a general interacting theory, where the mode expansion given in lecture for $`\phi`$ does _not_ apply. But as far as the system is translational and Lorentz invariant, both (11) and (below

<a id="eq-12"></a>

```math
U_{y} \text{ is given by } ( 6 ) ) \quad U_{y} \phi ( x ) U_{y}^{\dagger} = \phi ( x + y ) \qquad \text{(12)}
```

are valid<sup><a id="fnref-1-1" href="#fn-1-1">1</a></sup>. Using (12) to prove that for Wightman function introduced in (1)

<a id="eq-13"></a>

```math
G_{+} ( x,x^{\prime} ) = G_{+} ( x - x^{\prime} ) . \qquad \text{(13)}
```

You need not to show it for other functions, but should realize the same is true for all two-point functions defined at the beginning of this pset.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Using (11) and the result of part (b) show that one can write $`G_{+} ( x,x^{\prime} )`$ as

<a id="eq-14"></a>

```math
G_{+} ( x,x^{\prime} ) = \theta ( t - t^{\prime} ) G ( ( x - x^{\prime} )^{2} ) + \theta ( t^{\prime} - t ) G^{*} ( ( x - x^{\prime} )^{2} ) \qquad \text{(14)}
```

where $`G ( y )`$ is some function which satisfies

<a id="eq-15"></a>

```math
G ( y ) = G^{*} ( y ) , \quad \text{ for } y> 0 . \qquad \text{(15)}
```

</div>

</div>

<div class="footnote" style="font-size:0.85em"><hr class="footnote" align="left" width="43%" style="width:43%;height:1px;border:0;margin:1.2em auto 0.7em 0;background:currentColor;opacity:0.6">

<a id="fn-1-1"></a>**1.** One can prove this by using the expressions of $`H,P^{i}`$ and $`M^{\mu \nu}`$ in terms of $`\phi`$ and $`\pi_{\phi}`$ and canonical commutation relations between $`\phi`$ and $`\pi_{\phi}`$. [↩](#fnref-1-1)

</div>

<div align="right"><a href="pdf/mit8_323_s23_pset04.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset04.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Now take $`\phi`$ to be real and show that for Feynman function $`G_{F}`$

<a id="eq-16"></a>

```math
G_{F} ( x,x^{\prime} ) = G ( ( x - x^{\prime} )^{2} ) \qquad \text{(16)}
```

where function $`G`$ in the above equation is the same as that in (14).

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Particle production by an external source (60 points)**<br>
_This problem is developed from Peskin and Schroeder’s example on p. 32 and prob. 4.1. It is the simplest example in which the S-matrix can be calculated exactly._

Consider a free scalar field theory with an external “source” $`J ( x )`$, whose Lagrangian density can be written as

<a id="eq-17"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} + J ( x ) \phi = \mathcal{L}_{0} + J ( x ) \phi \qquad \text{(17)}
```

where $`\mathcal{L}_{0}`$ is the Lagrangian density for a free scalar and $`J ( x )`$ is a fixed function. We assume that it has the the following properties

<a id="eq-18"></a>

```math
J ( t, \vec{x} ) \to 0 , \quad t \to \pm \infty , \quad | \vec{x} |\to \infty \qquad \text{(18)}
```

and its Fourier transform

<a id="eq-19"></a>

```math
J ( p ) = \int d^{4} xe^{- ip \cdot x} J ( x ) \qquad \text{(19)}
```

is analytic in the complex $`\omega`$ plane.

Since $`J ( x )`$ depends on time, the system does not have time translation symmetry. In particular, the vacuum at past infinity $`| 0 , - \infty \rangle`$ will be _different_ from the one at future infinity $`| 0 , + \infty \rangle`$. Suppose we start with the vacuum state $`| 0 , - \infty \rangle`$ at $`t = -\infty`$, in the Heisenberg picture, the system remains in the same state $`| 0 , - \infty \rangle`$ at all times. At $`t = + \infty`$, the system is then _not_ in the ground state (as $`| 0 , - \infty \rangle \neq | 0 , + \infty \rangle`$), and contains particle excitations. In other words, turning on a source $`J ( x )`$ has produced particles. Below we will find the relation between $`| 0 , - \infty \rangle`$ and $`| 0 , + \infty \rangle`$, and calculate the probability for producing particles. At $`t = -\infty`$, since $`J = 0`$, we have a free theory, and $`\phi`$ can be written as

<a id="eq-20"></a>

```math
\phi ( x ) = \phi_{in} ( x ) \equiv \int \frac{d^{3} k}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left[ a_{in} ( \vec{k} ) e^{ik \cdot x} + a_{in}^{\dagger} ( \vec{k} ) e^{- ik \cdot x} \right] , \quad t \to -\infty \qquad \text{(20)}
```

where

<a id="eq-21"></a>

```math
[ a_{in} ( \vec{k} ) ,a_{in}^{\dagger} ( \vec{k}^{\prime} ) ] = ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}^{\prime} ) . \qquad \text{(21)}
```

We can then define the past vacuum as

<a id="eq-22"></a>

```math
a_{in} ( \vec{k} ) | 0 , - \infty \rangle = 0 , \quad \langle 0 , -\infty | 0 , - \infty \rangle = 1 \qquad \text{(22)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset04.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset04.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

and particles (in the past infinity) can be defined by acting $`a_{in}^{\dagger}`$ on this vacuum. For example an $`n`$-particle state in the past infinity can be written as

<a id="eq-23"></a>

```math
| \vec{k}_{1} , \cdots \vec{k}_{n} , - \infty \rangle = \sqrt{2 \omega_{\vec{k}_{1}}} \cdots \sqrt{2 \omega_{\vec{k}_{n}}} a_{in}^{\dagger} ( \vec{k}_{1} ) \cdots a_{in}^{\dagger} ( \vec{k}_{n} ) | 0 , - \infty \rangle \qquad \text{(23)}
```

with normalization for a single-particle state

<a id="eq-24"></a>

```math
\left\langle \vec{k} , -\infty | \vec{k}^{\prime} , -\infty \right\rangle = 2 \omega_{\vec{k}} ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}^{\prime} ) . \qquad \text{(24)}
```

Similarly, at $`t = + \infty`$, since $`J = 0`$, we again have a free theory, and $`\phi`$ can be written as

<a id="eq-25"></a>

```math
\phi ( x ) = \phi_{out} \equiv \int \frac{d^{3} k}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left[ a_{out} ( \vec{k} ) e^{ik \cdot x} + a_{out}^{\dagger} ( \vec{k} ) e^{- ik \cdot x} \right] , \quad t \to + \infty . \qquad \text{(25)}
```

with the future vacuum defined as

<a id="eq-26"></a>

```math
a_{out} ( \vec{k} ) | 0 , + \infty \rangle = 0 , \quad \langle 0 , + \infty | 0 , + \infty \rangle = 1 \qquad \text{(26)}
```

and an $`n`$-particle state written as

<a id="eq-27"></a>

```math
| \vec{k}_{1} , \cdots \vec{k}_{n} , + \infty \rangle = \sqrt{2 \omega_{\vec{k}_{1}}} \cdots \sqrt{2 \omega_{\vec{k}_{n}}} a_{out}^{\dagger} ( \vec{k}_{1} ) \cdots a_{out}^{\dagger} ( \vec{k}_{n} ) | 0 , + \infty \rangle . \qquad \text{(27)}
```

Due to the presence of the external source $`J ( x )`$, the past and future annihilation operators $`a_{in}`$ and $`a_{out}`$ are different. $`\phi ( t, \vec{x} )`$ with $`-\infty <t< + \infty`$ interpolates between (20) and (25).

We consider that the system starts in the vacuum, i.e.

<a id="eq-28"></a>

```math
| \Psi \rangle = | 0 , - \infty \rangle . \qquad \text{(28)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>For general $`t`$, solve the classical equation of motion for (17) and show that the solution can be written in a form

<a id="eq-29"></a>

```math
\phi ( x ) = \phi_{0} ( x ) + i \int d^{4} xG ( x - x^{\prime} ) J ( x^{\prime} ) \qquad \text{(29)}
```

where $`\phi_{0} ( x )`$ is a solution of the homogeneous equation

<a id="eq-30"></a>

```math
( - \partial^{2} + m^{2} ) \phi_{0} ( x ) = 0 \qquad \text{(30)}
```

and $`G ( x - x^{\prime} )`$ is a Green function satisfying

<a id="eq-31"></a>

```math
( - \partial^{2} + m^{2} ) G ( x - x^{\prime} ) = - i\delta^{( 4 )} ( x - x^{\prime} ) . \qquad \text{(31)}
```

We have discussed various types of Green functions, the retarded, advanced, and Feynman Green functions. Which one we should use here?

<div align="right"><a href="pdf/mit8_323_s23_pset04.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset04.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Now consider the quantum theory and promote $`\phi`$ to a quantum operator, with (29) now an operator equation. Show that $`\phi_{0}`$ in (29) should be given by $`\phi_{in}`$ introduced in (20).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Evaluate (29) at $`t = + \infty`$ to find the relation between $`a_{out} ( \vec{k} )`$ and $`a_{in} ( \vec{k} )`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Using (c) show that the expectation value $`\lambda`$ for the total number of particles produced is given by

<a id="eq-32"></a>

```math
\lambda = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} | J ( k ) |^{2} . \qquad \text{(32)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>Show that we can write

<a id="eq-33"></a>

```math
a_{out} ( \vec{k} ) = S^{\dagger} a_{in} ( \vec{k} ) S, \qquad \text{(33)}
```

with $`S`$ a unitary operator given by

<a id="eq-34"></a>

```math
S \equiv e^{iB} , \quad B = \int d^{4} xJ ( x ) \phi_{in} ( x ) . \qquad \text{(34)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(f) </span>Use (33) to show that

<a id="eq-35"></a>

```math
S | 0 , + \infty \rangle = | 0 , - \infty \rangle \qquad \text{(35)}
```

and

<a id="eq-36"></a>

```math
S | \vec{k}_{1} , \cdots \vec{k}_{n} , + \infty \rangle = | \vec{k}_{1} , \cdots \vec{k}_{n} , - \infty \rangle . \qquad \text{(36)}
```

<a id="note"></a>**Note:** The results of this part indicate that $`S`$ is in fact the S-matrix operator of the system, i.e. for any free theory state $`| \alpha \rangle`$ and $`| \beta \rangle`$,

<a id="eq-37"></a>

```math
S_{\beta \alpha} \equiv \langle \beta , + \infty | \alpha , - \infty \rangle = \langle \beta , -\infty | S | \alpha , - \infty \rangle . \qquad \text{(37)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(g) </span>In the following parts we will compute the probability of producing $`n`$ particles. Before doing that, in this part we develop a technical tool to make that task easier. Show that we can write $`S`$ as

<a id="eq-38"></a>

```math
S = e^{iB} = e^{F} e^{G} e^{- \tfrac{1}{2} \lambda} \qquad \text{(38)}
```

with

<a id="eq-39"></a>

```math
\begin{aligned} F &= i \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} J ( k ) a_{in}^{\dagger} ( k ) , \quad G = i \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} J ( - k ) a_{in} ( k ) \\ & \quad \text{ and } \lambda \text{ was introduced in } ( 3 2 ) . \end{aligned} \qquad \text{(39)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(h) </span>Use (35) and (38) to find the vacuum to vacuum probability , i.e.

<a id="eq-40"></a>

```math
P_{0} = | \langle 0 , + \infty | 0 , - \infty \rangle |^{2} . \qquad \text{(40)}
```

$`P_{0}`$ is the probability of no particle production.

<div align="right"><a href="pdf/mit8_323_s23_pset04.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset04.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(i) </span>Use (36) and (38) to show that

<a id="eq-41"></a>

```math
\left\langle \vec{k}_{1} , \cdots , \vec{k}_{n} , + \infty | 0 , -\infty \right\rangle = i^{n} J ( k_{1} ) \cdots J ( k_{n} ) e^{- \tfrac{1}{2} \lambda} . \qquad \text{(41)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(j) </span>The probability $`dP`$ of finding exactly $`n`$ particles with one particle in the range $`d^{3} \vec{k}_{1}`$ around $`\vec{k}_{1}`$, one particle in the range $`d^{3} \vec{k}_{2}`$ around $`\vec{k}_{2} , \cdots`$, one particle in the range $`d^{3} \vec{k}_{n}`$ around $`\vec{k}_{n}`$ can be shown to be given by

<a id="eq-42"></a>

```math
dP = \left| \left\langle \vec{k}_{1} , \cdots , \vec{k}_{n} , + \infty | 0 , -\infty \right\rangle \right|^{2} \prod_{i = 1}^{n} \left( \frac{d^{3} \vec{k}_{i}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}_{i}}} \right) . \qquad \text{(42)}
```

Use (42) to show that the probability of finding exactly $`n`$ particles is

<a id="eq-43"></a>

```math
P_{n} = e^{- \lambda} \frac{\lambda^{n}}{n !} . \qquad \text{(43)}
```

This is Poisson distribution with average particle number $`\lambda`$.

[_Note:_ I am not asking you to derive (42). The equation of course looks quite intuitive and many of you may be able to guess it. We will discuss its precise derivation a bit later. ]

</div>

</div>

<a id="remarks-on-problem-2"></a>**Remarks on problem 2:**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>While the setup of this problem is very simple, the notion that in a timedependent situation the past and future vacua are inequivalent (and the resulting particle production) is very general and plays very important roles in cosmology and black holes. In particular, the famous Hawking radiation from black holes is also a consequence of this.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>We notice that only the on-shell part of $`J ( k )`$ (i.e. with $`k^{0} = \omega_{k}`$) contributes to the particle production. This is just field theory analog of the resonance effect for a forced harmonic oscillator.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>Suppose we turn on the source $`J`$ very slowly and very slowly turn it off, from the adiabatic theorem of quantum mechanics, we expect the system to remain in the vacuum throughout, i.e. there is no particle production. Indeed to see this in our discussion, in the adiabatic limit $`J ( \omega , \vec{k} )`$ will be nonzero only for $`\omega`$ close to zero and there is no on-shell component.

</div>


---

[← Problem Set 3 Solutions](44-problem-set-3-solutions.md) · [Contents](00-contents.md) · [Problem Set 4 Solutions →](46-problem-set-4-solutions.md)
