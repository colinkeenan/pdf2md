[← Problem Set 1 Solutions](40-problem-set-1-solutions.md) · [Contents](00-contents.md) · [Problem Set 2 Solutions →](42-problem-set-2-solutions.md)

---

# Problem Set 2

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-2"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset02.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 2

Feb. 14, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 2

- Weinberg vol 1 Chap. 1

**Notes:**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**Conventions on Fourier transform and the Dirac delta function**

- Fourier transform of $`\phi ( \vec{x} ,t )`$ is defined as

  <a id="eq-1"></a>

  ```math
  \tilde{\phi} ( \vec{k} , \omega ) = \int dtd^{3} \vec{x} e^{i\omega t - i \vec{k} \cdot \vec{x}} \phi ( \vec{x} ,t ) \qquad \text{(1)}
  ```

  with the inverse transform given by

  <a id="eq-2"></a>

  ```math
  \phi ( \vec{x} ,t ) = \int \frac{d\omega}{2 \pi} \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} e^{- i\omega t + i \vec{k} \cdot \vec{x}} \tilde{\phi} ( \vec{k} , \omega ) . \qquad \text{(2)}
  ```

  We will often suppress the tilde on $`\tilde{\phi} ( \vec{k} , \omega )`$ and simply write it as $`\phi ( \vec{k} , \omega )`$, distinguishing it from $`\phi ( \vec{x} ,t )`$ by their arguments.

- <span class="fix" data-was="Note &#36;&#96;\infty&#96;&#36;" data-by="Claude">Note</span>

  <a id="eq-3"></a>

  <!-- pdf2md:fix \int_{-\infty} dxe^{ikx} = 2 \pi \delta ( k ) , \qquad \text{(3)} -->

  ```math
  \int_{-\infty}^{\infty} dx \, e^{ikx} = 2 \pi \delta ( k ) , \qquad \text{(3)}
  ```
  <!-- mdBun:corrected by="Claude" -->

  > [!NOTE]
  > **Edited by Claude.** The upper limit ∞ of the integral was missing.

  and it higher dimensional generalizations

  <a id="eq-4"></a>

  ```math
  \int d^{3} \vec{x} e^{i \vec{k} \cdot \vec{x}} = ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} ) \qquad \text{(4)}
  ```

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Lorentz transformations**

<div align="right"><a href="pdf/mit8_323_s23_pset02.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset02.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

- A Lorentz transformation acts on $`x^{\mu}`$ and $`p^{\mu}`$ as

  <a id="eq-5"></a>

  ```math
  x^{\mu} \to x^{\prime \mu} = \Lambda^{\mu}{}_{\nu} x^{\nu} , \quad p^{\mu} \to p^{\prime \mu} = \Lambda^{\mu}{}_{\nu} p^{\nu} \qquad \text{(5)}
  ```

  where the matrix $`\Lambda^{\mu}{}_{\nu}`$ satisfies the relation

  <a id="eq-6"></a>

  ```math
  \Lambda^{\mu}{}_{\rho} \Lambda^{\nu}{}_{\lambda} \eta^{\rho \lambda} = \eta^{\mu \nu} \qquad \text{(6)}
  ```

  or in a matrix notation

  <a id="eq-7"></a>

  ```math
  \Lambda \eta \Lambda^{t} = \eta \qquad \text{(7)}
  ```

  where the superscript $`t`$ denotes transpose. We can raise and lower the indices of $`\Lambda`$ by $`\eta^{\mu \nu}`$ and $`\eta_{\mu \nu}`$, and equation (7) can also be written as

  <a id="eq-8"></a>

  ```math
  \Lambda_{\mu}^{\rho} \Lambda_{\nu}{}^{\lambda} \eta_{\rho \lambda} = \eta_{\mu \nu} . \qquad \text{(8)}
  ```

- Under a Lorentz transformation (5), a scalar field transforms as

  <a id="eq-9"></a>

  ```math
  \phi ( x ) \to \phi^{\prime} ( x^{\prime} ) = \phi ( x ) ; \qquad \text{(9)}
  ```

  a vector field transforms as

  <a id="eq-10"></a>

  ```math
  A_{\mu} ( x ) \to A_{\mu}^{\prime} ( x^{\prime} ) = \Lambda_{\mu}^{\nu} A_{\nu} ( x ) ; \qquad \text{(10)}
  ```

  a second rank tensor field transforms as

  <a id="eq-11"></a>

  ```math
  T_{\mu\nu}(x) \to T'_{\mu\nu}(x') = \Lambda_{\mu}{}^{\lambda}\Lambda_{\nu}{}^{\rho}T_{\lambda\rho}(x) \qquad \text{(11)}
  ```

  and so on.

- Infinitesimal Lorentz transformations take the form

  <a id="eq-12"></a>

  ```math
  \Lambda_{\mu}{}^{\nu} = \delta_{\mu}^{\nu} + \omega_{\mu}^{\nu} \qquad \text{(12)}
  ```

  where

  <a id="eq-13"></a>

  ```math
  \omega_{\mu \nu} = - \omega_{\nu \mu} , \quad \omega_{\mu}{}^{\nu} = \eta^{\nu \lambda} \omega_{\mu \lambda} \qquad \text{(13)}
  ```

  are infinitesimal numbers.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>All single-particle states used below follow relativistic normalization, i.e.

<a id="eq-14"></a>

```math
\boxed{| k \rangle = \sqrt{2 \omega_{\vec{k}}} a_{\vec{k}}^{\dagger} | 0 \rangle} . \qquad \text{(14)}
```

</div>

<a id="problem-set-2"></a>**Problem Set 2**<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_pset02.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p3" href="pdf/mit8_323_s23_pset02.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></span> 1. **Problem with relativistic quantum mechanics (20 points)**<br>
The Schrodinger equation for a free non-relativistic particle is

<a id="eq-15"></a>

```math
i\partial_{t} \psi ( \vec{x} ,t ) = - \frac{1}{2 m} \nabla^{2} \psi ( \vec{x} ,t ) . \qquad \text{(15)}
```

The generalization of the above equation to a free relativistic particle is the so-called Klein-Gordon equation

<a id="eq-16"></a>

```math
\partial_{t}^{2} \psi ( \vec{x} ,t ) -\nabla^{2} \psi ( \vec{x} ,t ) + m^{2} \psi ( \vec{x} ,t ) = 0 . \qquad \text{(16)}
```

We emphasize that in both (15) and (16), $`\psi ( \vec{x} ,t )`$ is interpreted as a wave function for dynamical variable $`\vec{x} ( t )`$ rather than a dynamical field.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>As a reminder, derive from (15) the continuity equation for the probability

<a id="eq-17"></a>

```math
\partial_{t} \rho + \nabla \cdot \vec{J} = 0 , \qquad \text{(17)}
```

where

<a id="eq-18"></a>

```math
\rho = | \psi |^{2} , \quad \vec{J} = - \frac{i}{2 m} ( \psi^{*} \nabla \psi - \psi \nabla \psi^{*} ) . \qquad \text{(18)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Suppose $`\psi ( \vec{x} ,t )`$ has the plane wave form, i.e.

<a id="eq-19"></a>

```math
\psi ( \vec{x} ,t ) \propto e^{i \vec{k} \cdot \vec{x}} \qquad \text{(19)}
```

for some real vector $`\vec{k}`$, find the solutions to (16).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Show that the Klein-Gordon equation also leads to a continuity equation (17) with now $`\rho`$ and $`\vec{J}`$ given by

<a id="eq-20"></a>

```math
\rho = \frac{i}{2 m} ( \psi^{*} \partial_{t} \psi - \psi \partial_{t} \psi^{*} ) , \quad \vec{J} = - \frac{i}{2 m} ( \psi^{*} \nabla \psi - \psi \nabla \psi^{*} ) . \qquad \text{(20)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Argue that $`\rho`$ in (20) cannot be interpreted as probability density.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Commutation relations of annihilation and creation operators (20 points)**<br>
For the real scalar field theory discussed in lecture, i.e.

<a id="eq-21"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} \qquad \text{(21)}
```

we showed that the time evolution of quantum operator $`\phi ( \vec{x} ,t )`$ is given by

<a id="eq-22"></a>

```math
\phi ( \vec{x} ,t ) = \int \frac{d^{3} k}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left( a_{\vec{k}} u_{\vec{k}} ( \vec{x} ,t ) + a_{\vec{k}}^{\dagger} u_{\vec{k}}^{*} ( \vec{x} ,t ) \right) \qquad \text{(22)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset02.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset02.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

where

<a id="eq-23"></a>

```math
\omega_{\vec{k}} = \sqrt{\vec{k}^{2} + m^{2}} , \quad u_{\vec{k}} ( \vec{x} ,t ) = e^{- i\omega_{\vec{k}} t + i \vec{k} \cdot \vec{x}} . \qquad \text{(23)}
```

We use $`\pi ( \vec{x} ,t )`$ to denote the momentum density conjugate to $`\phi`$. The canonical commutation relations among $`\phi`$ and $`\pi`$ are

<a id="eq-24"></a>

```math
[ \phi ( \vec{x} ,t ) ,\phi ( \vec{x}^{\prime} ,t ) ] = 0 = [ \pi ( \vec{x} ,t ) ,\pi ( \vec{x}^{\prime} ,t ) ] , \quad [ \phi ( \vec{x} ,t ) ,\pi ( \vec{x}^{\prime} ,t ) ] = i\delta^{( 3 )} ( \vec{x} - \vec{x}^{\prime} ) . \qquad \text{(24)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that it is enough to impose (24) at $`t = 0`$. In other words, once we impose them at $`t = 0`$, then the relations at general $`t`$ are automatically satisfied.

<a id="note"></a>_Note: This statement in fact applies not only to_ $`V ( \phi ) = \tfrac{1}{2} m^{2} \phi^{2}`$_, but any potential_ $`V ( \phi )`$_._

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Express $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$ in terms of $`\phi ( \vec{k} )`$ and $`\pi ( \vec{k} )`$, where $`\phi ( \vec{k} )`$ and $`\pi ( \vec{k} )`$ are Fourier transforms of $`\phi ( \vec{x} ,t = 0 )`$ and $`\pi ( \vec{x} ,t = 0 )`$, i.e.

<a id="eq-25"></a>

```math
\phi ( \vec{k} ) = \int d^{3} xe^{- i \vec{k} \cdot \vec{x}} \phi ( \vec{x} ,t = 0 ) \qquad \text{(25)}
```

and similarly for $`\pi`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Using the expressions you derived in part (b) to deduce the commutations relations

<a id="eq-26"></a>

```math
[ a_{\vec{k}} ,a_{\vec{k}^{\prime}} ] , \quad [ a_{\vec{k}}^{\dagger} ,a_{\vec{k}^{\prime}}^{\dagger} ] , \quad [ a_{\vec{k}} ,a_{\vec{k}^{\prime}}^{\dagger} ] \qquad \text{(26)}
```

from the commutation relations (24) at $`t = 0`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**Expressing Noether charges in terms of creation and annihilation operators (20 points)**<br>
In pset 1 you obtained the conserved charges associated with spacetime translational symmetries for a complex scalar field theory. The results there can be easily converted to the corresponding expressions for a real scalar field theory (21).

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Express the Hamiltonian $`H`$ of (21) in terms of $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Express the conserved charges $`P^{i}`$ for spatial translations for (21) in terms of $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Starting with

<a id="eq-27"></a>

```math
\phi ( 0 , 0 ) = \int \frac{d^{3} k}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left( a_{\vec{k}} + a_{\vec{k}}^{\dagger} \right) \qquad \text{(27)}
```

show that under the action of translation operators

<a id="eq-28"></a>

```math
\phi ( \vec{x} ,t ) = e^{iHt - iP^{i} x^{i}} \phi ( 0 , 0 ) e^{- iHt + iP^{i} x^{i}} . \qquad \text{(28)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset02.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset02.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

<a id="note-2"></a>_Note: This problem becomes trivial if you recall the following formula for a harmonic oscillator_

<a id="eq-29"></a>

```math
e^{i\alpha N} ae^{- i\alpha N} = e^{- i\alpha} a, \quad N = a^{\dagger} a \qquad \text{(29)}
```

and $`\alpha`$ is a constant.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**Noether charges for Lorentz symmetries of the real scalar field theory (20 points + 10 bonus points)**<br>
In this problem we work out the conserved current corresponding to Lorentz symmetries of (21).

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Consider an infinitesimal Lorentz transformation (12)–(13). Show that (12) satisfies (6) to first order in $`\omega_{\mu \nu}`$, so does give a Lorentz transformation.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Write down how $`\phi`$ transforms under an infinitesimal Lorentz transformation (see (9)) and show that the conserved Noether current for this transformation can be written as

<a id="eq-30"></a>

```math
J^{\mu \lambda \nu} = x^{\lambda} T^{\mu \nu} - x^{\nu} T^{\mu \lambda} \qquad \text{(30)}
```

where $`T^{\mu \nu}`$ is the conserved energy-momentum tensor which we have already derived in pset 1.

<a id="note-3"></a>_Note: this part does not involve complicated calculations. If you find yourself in a massive calculation, pause, and try to find a simpler approach._

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Use the conservation of the energy-momentum tensor to verify that the current (30) is indeed conserved, i.e.

<a id="eq-31"></a>

```math
\partial_{\mu} J^{\mu \lambda \nu} = 0 . \qquad \text{(31)}
```

**This problem is complete if you finish the above parts. The part below is an instructive exercise, but is calculation heavy. It is given as a bonus problem (10 extra points) for those of you who would like to have more fun.**

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Consider the conserved charges associated with $`J^{\mu \lambda \nu}`$

<a id="eq-32"></a>

```math
M^{\lambda \nu} = \int d^{3} xJ^{0 \lambda \nu} \qquad \text{(32)}
```

Express the conserved charges $`M^{\mu \nu}`$ for Lorentz symmetries for (21) in terms of $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$.

</div>

</div>


---

[← Problem Set 1 Solutions](40-problem-set-1-solutions.md) · [Contents](00-contents.md) · [Problem Set 2 Solutions →](42-problem-set-2-solutions.md)
