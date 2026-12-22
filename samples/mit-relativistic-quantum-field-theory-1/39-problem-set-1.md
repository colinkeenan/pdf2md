[← Recitation 10](38-recitation-10.md) · [Contents](00-contents.md) · [Problem Set 1 Solutions →](40-problem-set-1-solutions.md)

---

# Problem Set 1

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-1"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset01.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 1

Feb. 6, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Sec. 2.1 and 2.2

- Weinberg vol 1 Chap. 1

<a id="review-of-special-relativity"></a>**Review of Special Relativity: Lorentz transformations**

- We use the notation

  <a id="eq-1"></a>

  ```math
  x^{\mu} = ( x^{0} ,x^{i} ) = ( t,x^{1} ,x^{2} ,x^{3} ) = ( t, \vec{x} ) . \qquad \text{(1)}
  ```

  When used in the argument of a function we often simply write $`x^{\mu}`$ as $`x`$, e.g.

  <a id="eq-2"></a>

  ```math
  \phi ( x^{\mu} ) \equiv \phi ( x ) . \qquad \text{(2)}
  ```

  The four momentum is written as

  <a id="eq-3"></a>

  ```math
  p^{\mu} = ( p^{0} ,p^{i} ) = ( E, \vec{p} ) \qquad \text{(3)}
  ```

  and the derivative

  <a id="eq-4"></a>

  ```math
  \partial_{\mu} \equiv \frac{\partial}{\partial x^{\mu}} = \left( \frac{\partial}{\partial t} , \frac{\partial}{\partial x^{i}} \right) = ( \partial_{t} , \nabla ) . \qquad \text{(4)}
  ```

- We use the mostly-plus form of the Minkowski metric, i.e.

  <a id="eq-5"></a>

  ```math
  \eta^{\mu \nu} = \text{ diag } ( - 1 , 1 , 1 , 1 ) = \eta_{\mu \nu} \qquad \text{(5)}
  ```

  where diag$`( \cdots )`$ denotes a diagonal matrix with diagonal entries given by $`\cdots`$. $`\eta_{\mu \nu}`$ is the inverse of $`\eta^{\mu \nu}`$, as

  <a id="eq-6"></a>

  ```math
  \eta_{\mu \lambda} \eta^{\lambda \nu} = \delta_{\mu}{}^{\nu} \qquad \text{(6)}
  ```

  where $`\delta_{\mu}^{\nu}`$ is the Kronecker delta symbol.

- Note

  <a id="eq-7"></a>

  ```math
  x_{\mu} = \eta_{\mu \nu} x^{\nu} = ( - t, \vec{x} ) , \quad p_{\mu} = ( - p^{0} ,p^{i} ) = ( - E, \vec{p} ) . \qquad \text{(7)}
  ```

<div align="right"><a href="pdf/mit8_323_s23_pset01.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset01.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

- We will also use the notation

  <a id="eq-8"></a>

  ```math
  x^{2} \equiv x^{\mu} x_{\mu} = - t^{2} + \vec{x}^{2} , \qquad \text{(8)}
  ```

  <a id="eq-9"></a>

  ```math
  p^{2} \equiv p_{\mu} p^{\mu} = - E^{2} + \vec{p}^{2} \qquad \text{(9)}
  ```

  and

  <a id="eq-10"></a>

  ```math
  p \cdot x \equiv p_{\mu} x^{\mu} = p^{\mu} x_{\mu} = - Et + \vec{x} \cdot \vec{p} . \qquad \text{(10)}
  ```

- A Lorentz transformation acts on $`x^{\mu}`$ and $`p^{\mu}`$ as

  <a id="eq-11"></a>

  ```math
  x^{\mu} \to x^{\prime \mu} = \Lambda^{\mu}{}_{\nu} x^{\nu} , \quad p^{\mu} \to p^{\prime \mu} = \Lambda^{\mu}{}_{\nu} p^{\nu} \qquad \text{(11)}
  ```

  where the matrix $`\Lambda^{\mu}{}_{\nu}`$ satisfies the relation

  <a id="eq-12"></a>

  ```math
  \Lambda^{\mu}{}_{\rho} \Lambda^{\nu}{}_{\lambda} \eta^{\rho \lambda} = \eta^{\mu \nu} \qquad \text{(12)}
  ```

  or in a matrix notation

  <a id="eq-13"></a>

  ```math
  \Lambda \eta \Lambda^{t} = \eta \qquad \text{(13)}
  ```

  where the superscript $`t`$ denotes transpose. We can raise and lower the indices of $`\Lambda`$ by $`\eta^{\mu \nu}`$ and $`\eta_{\mu \nu}`$, and equation (13) can also be written as

  <a id="eq-14"></a>

  ```math
  \Lambda_{\mu}^{\rho} \Lambda_{\nu}{}^{\lambda} \eta_{\rho \lambda} = \eta_{\mu \nu} . \qquad \text{(14)}
  ```

- Under a Lorentz transformation (11), a scalar field transforms as

  <a id="eq-15"></a>

  ```math
  \phi ( x ) \to \phi^{\prime} ( x^{\prime} ) = \phi ( x ) ; \qquad \text{(15)}
  ```

  a vector field transforms as

  <a id="eq-16"></a>

  ```math
  A_{\mu} ( x ) \to A_{\mu}^{\prime} ( x^{\prime} ) = \Lambda_{\mu}^{\nu} A_{\nu} ( x ) ; \qquad \text{(16)}
  ```

  a second rank tensor field transforms as

  <a id="eq-17"></a>

  ```math
  T_{\mu\nu}(x) \to T'_{\mu\nu}(x') = \Lambda_{\mu}{}^{\lambda}\Lambda_{\nu}{}^{\rho}T_{\lambda\rho}(x) \qquad \text{(17)}
  ```

  and so on.

- Infinitesimal Lorentz transformations take the form

  <a id="eq-18"></a>

  ```math
  \Lambda_{\mu}^{\nu} = \delta_{\mu}^{\nu} + \omega_{\mu}{}^{\nu} \qquad \text{(18)}
  ```

  where

  <a id="eq-19"></a>

  ```math
  \omega_{\mu \nu} = - \omega_{\nu \mu} , \quad \omega_{\mu}^{\nu} = \eta^{\nu \lambda} \omega_{\mu \lambda} \qquad \text{(19)}
  ```

  are infinitesimal numbers.

<div align="right"><a href="pdf/mit8_323_s23_pset01.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset01.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<a id="problem-set-1"></a>**Problem Set 1**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**Review: Quantum harmonic oscillator in the Heisenberg picture (25 points)**<br>
Consider the Hamiltonian for a unit mass harmonic oscillator with frequency $`\omega`$

<a id="eq-20"></a>

```math
H = \frac{1}{2} ( \hat{p}^{2} + \omega^{2} \hat{x}^{2} ) . \qquad \text{(20)}
```

In the Heisenberg picture $`\hat{p} ( t )`$ and $`\hat{x} ( t )`$ are dynamical variables which evolve with time. They obey the equal-time commutation relation

<a id="eq-21"></a>

```math
[ \hat{x} ( t ) , \hat{p} ( t ) ] = i. \qquad \text{(21)}
```

Here and below we set $`\hbar = 1`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Obtain the Heisenberg evolution equations for $`\hat{x} ( t )`$ and $`\hat{p} ( t )`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Suppose the initial conditions at $`t = 0`$ are given by

<a id="eq-22"></a>

```math
\hat{x} ( 0 ) = \hat{x} , \quad \hat{p} ( 0 ) = \hat{p} \qquad \text{(22)}
```

find $`\hat{x} ( t )`$ and $`\hat{p} ( t )`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>It is convenient to introduce operators $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$ defined by

<a id="eq-23"></a>

```math
\hat{x} ( t ) = \sqrt{\frac{1}{2 \omega}} ( \hat{a} ( t ) + \hat{a}^{\dagger} ( t ) ) , \quad \hat{p} ( t ) = - i \sqrt{\frac{\omega}{2}} ( \hat{a} ( t ) - \hat{a}^{\dagger} ( t ) ) . \qquad \text{(23)}
```

Show that $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$ satisfy equal-time commutation relation

<a id="eq-24"></a>

```math
[ \hat{a} ( t ) , \hat{a}^{\dagger} ( t ) ] = 1 . \qquad \text{(24)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Express the Hamiltonian in terms of $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>Obtain the Heisenberg equations for $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(f) </span>Suppose the initial conditions at $`t = 0`$ are given by

<a id="eq-25"></a>

```math
\hat{a} ( 0 ) = \hat{a} , \quad \hat{a}^{\dagger} ( 0 ) = \hat{a}^{\dagger} \qquad \text{(25)}
```

find $`\hat{a} ( t )`$ and $`\hat{a}^{\dagger} ( t )`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(g) </span>Express $`\hat{x} ( t ) , \hat{p} ( t )`$ and the Hamiltonian $`H`$ in terms of $`\hat{a}`$ and $`\hat{a}^{\dagger}`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">2. </span>**Review: Lorentz transformations (15 points)**<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_pset01.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p4" href="pdf/mit8_323_s23_pset01.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></span> (a) Prove that the four-dimensional $`\delta`$-function

<a id="eq-26"></a>

```math
\delta^{( 4 )} ( p ) = \delta ( p^{0} ) \delta ( p^{1} ) \delta ( p^{2} ) \delta ( p^{3} ) \qquad \text{(26)}
```

is Lorentz invariant, i.e

<a id="eq-27"></a>

```math
\delta^{( 4 )} ( p ) = \delta^{( 4 )} ( \tilde{p} ) \qquad \text{(27)}
```

where $`\tilde{p}^{\mu}`$ is a Lorentz transformation of $`p`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that

<a id="eq-28"></a>

```math
\omega_{1} \delta^{( 3 )} ( \vec{k}_{1} - \vec{k}_{2} ) \qquad \text{(28)}
```

is Lorentz invariant, i.e.

<a id="eq-29"></a>

```math
= \omega_{1}^{\prime} \delta^{( 3 )} ( \vec{k}_{1}^{\prime} - \vec{k}_{2}^{\prime} ) . \qquad \text{(29)}
```

$`\vec{k}_{1}`$ and $`\vec{k}_{2}`$ are respectively the spatial part of four-vectors $`k_{1}^{\mu} = ( \omega_{1} , \vec{k}_{1} )`$ and $`k_{2}^{\mu} = ( \omega_{2} , \vec{k}_{2} )`$ which satisfy the on-shell condition

<a id="eq-30"></a>

```math
k_{1}^{2} = k_{2}^{2} = - m^{2} . \qquad \text{(30)}
```

$`k_{1}^{\prime \mu} = ( \omega_{1}^{\prime} , \vec{k}_{1}^{\prime} )`$ and $`k_{2}^{\prime \mu} = ( \omega_{2}^{\prime} , \vec{k}_{2}^{\prime} )`$ are related to $`k_{1}^{\mu} ,k_{2}^{\mu}`$ by a same Lorentz transformation.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>For any function $`f ( k ) = f ( k^{0} ,k^{1} ,k^{2} ,k^{3} )`$ prove that

<a id="eq-31"></a>

```math
\int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( k ) , \quad \omega_{\vec{k}} = \sqrt{\vec{k}^{2} + m^{2}} \qquad \text{(31)}
```

is Lorentz invariant in the sense that

<a id="eq-32"></a>

```math
\int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( k ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{2 \omega_{\vec{k}}} f ( \tilde{k} ) \qquad \text{(32)}
```

where $`\tilde{k}^{\mu} = \Lambda^{\mu}{}_{\nu} k^{\nu}`$ is a Lorentz transformation of $`k^{\mu}`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**A complex scalar field (20 points)**<br>
Consider the field theory of a complex value scalar field $`\phi ( x )`$ with action

<a id="eq-33"></a>

```math
S = \int d^{4} x \left[ - \partial_{\mu} \phi^{*} \partial^{\mu} \phi - V ( | \phi |^{2} ) \right] , \quad | \phi |^{2} = \phi \phi^{*} . \qquad \text{(33)}
```

One could either consider the real and imaginary parts of $`\phi`$, or $`\phi`$ and $`\phi^{*}`$ as independent dynamical variables. The latter is more convenient in most situations.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Check the action (33) is Lorentz invariant (see (15)) and find the equations of motion.

<div align="right"><a href="pdf/mit8_323_s23_pset01.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset01.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Find the canonical conjugate momenta for $`\phi`$ and $`\phi^{*}`$, and the Hamiltonian $`H`$ for (33).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>The action (33) is invariant under transformation

<a id="eq-34"></a>

```math
\phi \to e^{i\alpha} \phi , \quad \phi^{*} \to e^{- i\alpha} \phi^{*} \qquad \text{(34)}
```

for arbitrary constant $`\alpha`$. When $`\alpha`$ is small, i.e. for an infinitesimal transformation, (34) become

<a id="eq-35"></a>

```math
\delta \phi = i\alpha \phi , \quad \delta \phi^{*} = - i\alpha \phi^{*} \qquad \text{(35)}
```

Use Noether theorem to find the corresponding conserved current $`j^{\mu}`$ and conserved charge $`Q`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Use equations of motion of part (a) to verify directly that $`j^{\mu}`$ is indeed conserved.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**The energy-momentum tensor for the complex scalar field theory (20 points)**<br>
In this problem we work out the energy-momentum tensor of the complex scalar theory (33).

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Under a spacetime translation

<a id="eq-36"></a>

```math
x^{\mu} \to x^{\prime \mu} = x^{\mu} + a^{\mu} \qquad \text{(36)}
```

a scalar field transforms as

<a id="eq-37"></a>

```math
\phi^{\prime} ( x^{\prime} ) = \phi ( x ) . \qquad \text{(37)}
```

Show that the action (33) is invariant under transformation $`\phi ( x ) \to \phi^{\prime} ( x )`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Write down the transformation of the scalar fields $`\phi`$ and $`\phi^{*}`$ for an infinitesimal translation, and use Noether theorem to find the corresponding conserved currents $`T^{\mu \nu}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>The conserved charge for a time translation

<a id="eq-38"></a>

```math
H = \int d^{3} xT^{0 0} \qquad \text{(38)}
```

should be identified with the total energy of the system, while that for a spatial translation

<a id="eq-39"></a>

```math
P^{i} = \int d^{3} xT^{0 i} \qquad \text{(39)}
```

should be identified with the total momentum. Thus $`T^{\mu \nu}`$ is referred to as the energy-momentum tensor. Write down the explicit expressions for $`H`$ and $`P^{i}`$. Compare $`H`$ obtained here with the Hamiltonian of problem 3(b).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Use equations of motion of problem 3(a) to verify directly that $`T^{\mu \nu}`$ is indeed conserved.

</div>

</div>


---

[← Recitation 10](38-recitation-10.md) · [Contents](00-contents.md) · [Problem Set 1 Solutions →](40-problem-set-1-solutions.md)
