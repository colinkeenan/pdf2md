[← Problem Set 2 Solutions](42-problem-set-2-solutions.md) · [Contents](00-contents.md) · [Problem Set 3 Solutions →](44-problem-set-3-solutions.md)

---

# Problem Set 3

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-3"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset03.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 3

Feb. 21, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 2

- Weinberg vol 1 Chap. 1

<a id="notes-useful-formulae"></a>**Notes: useful formulae**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>All single-particle states used below follow relativistic normalization, i.e.

<a id="eq-1"></a>

```math
\boxed{| k \rangle = \sqrt{2 \omega_{\vec{k}}} a_{\vec{k}}^{\dagger} | 0 \rangle} . \qquad \text{(1)}
```

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>The unitary quantum operator generating a spacetime translation $`y^{\mu}`$ is written as

<a id="eq-2"></a>

```math
U_{y} = e^{- iP^{\mu} y_{\mu}} = e^{iHy^{0} - iP^{i} y^{i}} , \quad P^{\mu} = ( H,P^{i} ) . \qquad \text{(2)}
```

_It should be understood that the vacuum energy is already subtracted from_ $`H`$_._ $`U_{y}`$ acts on creation and annihilation operators as

<a id="eq-3"></a>

```math
U_{y} a_{\vec{k}} U_{y}^{\dagger} = e^{- i\omega_{\vec{k}} y^{0} + ik^{i} y_{i}} a_{\vec{k}} = e^{ik \cdot y} a_{\vec{k}} , \quad U_{y} a_{\vec{k}}^{\dagger} U_{y}^{\dagger} = e^{- ik \cdot y} a_{\vec{k}}^{\dagger} . \qquad \text{(3)}
```

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>The quantum operator generating a Lorentz transformation is

<a id="eq-4"></a>

```math
U_{\Lambda} = e^{\tfrac{i}{2} \omega_{\mu \nu} M^{\mu \nu}} \qquad \text{(4)}
```

where $`\omega_{\mu \nu} = - \omega_{\nu \mu}`$ are finite constants.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>For a complex scalar field we also have the unitary operator which generates a phase rotation

<a id="eq-5"></a>

```math
U_{\alpha} = e^{- i\alpha Q} , \qquad \text{(5)}
```

where

<a id="eq-6"></a>

```math
Q = i \int d^{3} x [ \pi_{\phi^{*}} \phi^{*} - \pi_{\phi} \phi ] . \qquad \text{(6)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset03.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset03.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

</div>

**Problem Set 3**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**Lorentz transformations for operators and states (15 points)**

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>From the commutation relation of creation and annihilation operators $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$

<a id="eq-7"></a>

```math
[ a_{\vec{k}} ,a_{\vec{k}^{\prime}}^{\dagger} ] = ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}^{\prime} ) \qquad \text{(7)}
```

and the result of problem 2(b) of pset 1 argue that $`a_{\vec{k}} ,a_{\vec{k}}^{\dagger}`$ should transform under a Lorentz transformation as

<a id="eq-8"></a>

```math
a_{\vec{k}} \to \tilde{a}_{\vec{k}} = \sqrt{\frac{\omega_{\Lambda \vec{k}}}{\omega_{\vec{k}}}} a_{\Lambda \vec{k}} \qquad \text{(8)}
```

<a id="eq-9"></a>

```math
a_{\vec{k}}^{\dagger} \to \tilde{a}_{\vec{k}}^{\dagger} = \sqrt{\frac{\omega_{\Lambda \vec{k}}}{\omega_{\vec{k}}}} a_{\Lambda \vec{k}}^{\dagger} . \qquad \text{(9)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Using the expression of $`M_{\mu \nu}`$ of problem 4(c) of Pset 2 to compute

<a id="eq-10"></a>

```math
\frac{1}{2} [ \omega_{\mu \nu} M^{\mu \nu} ,a_{\vec{k}} ] , \quad \frac{1}{2} [ \omega_{\mu \nu} M^{\mu \nu} ,a_{\vec{k}}^{\dagger} ] \qquad \text{(10)}
```

where $`\omega_{\mu \nu} = - \omega_{\nu \mu}`$ are infinitesimal constant. Show that this indeed generates an infinitesimal Lorentz transformation in $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$ which are consistent with (8)–(9).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Now consider unitary operator generating finite Lorentz transformations

<a id="eq-11"></a>

```math
U_{\Lambda} = e^{\tfrac{i}{2} \omega_{\mu \nu} M^{\mu \nu}} \qquad \text{(11)}
```

where $`\omega_{\mu \nu}`$ are finite constants. Show that

<a id="eq-12"></a>

```math
U_{\Lambda} | 0 \rangle = | 0 \rangle \qquad \text{(12)}
```

i.e. the vacuum is Lorentz invariant. One can derive equations (8)–(9) by explicitly evaluating $`U_{\Lambda} a_{\vec{k}} U_{\Lambda}^{\dagger}`$ and $`U_{\Lambda} a_{\vec{k}}^{\dagger} U_{\Lambda}^{\dagger}`$. I will NOT ask you to show this. Assuming (8)–(9) show that

<a id="eq-13"></a>

```math
U_{\Lambda} | k \rangle = | \Lambda k \rangle . \qquad \text{(13)}
```

[**Note:** this part shows that _the vacuum is Lorentz invariant_.]

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Spatially localized states of a scalar particle (25 points)**<br>
In a quantum field theory there is no natural way to define position eigenvector $`| \vec{x} \rangle`$ as $`\vec{x}`$ is now simply a label, not an operator. Also there is a fundamental<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_pset03.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p3" href="pdf/mit8_323_s23_pset03.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></span> conflict: a perfectly localized state in space is not a Lorentz covariant concept as it picks out a reference frame (we cannot perfectly localize in time at the same time).

In the problem we will make these abstract statements concrete.

Consider states of the form

<a id="eq-14"></a>

```math
| \vec{r} ,t \rangle_{f} \equiv \int d^{3} \vec{k} f ( \vec{k} ) | k \rangle e^{- i \vec{k} \cdot \vec{r} + i\omega_{\vec{k}} t} , \qquad \text{(14)}
```

where $`f ( \vec{k} )`$ is a function to be determined and $`| k \rangle`$ is the one-particle state (1) of momentum $`\vec{k}`$ and energy $`\omega_{\vec{k}}`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Determine $`f ( \vec{k} )`$ by the condition of perfect localization

<a id="eq-15"></a>

```math
{}_{f} \langle \vec{r}_{1} ,t | \vec{r}_{2} ,t \rangle_{f} = \delta^{( 3 )} ( \vec{r}_{1} - \vec{r}_{2} ) . \qquad \text{(15)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>By acting unitary operator $`U_{\Lambda}`$ for a Lorentz transformation (as defined in (4)) on your result in part (a) show that $`| \vec{r} ,t \rangle`$ is _not_ Lorentz covariant, i.e.

<a id="eq-16"></a>

```math
U_{\Lambda} | \vec{r} ,t \rangle_{f} \neq | \Lambda \vec{r} , \Lambda t \rangle_{f} \qquad \text{(16)}
```

where $`\Lambda \vec{r}`$ and $`\Lambda t`$ denote Lorentz transformation of $`\vec{r} ,t`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>With $`f ( \vec{k} )`$ given by (a), consider the overlap $`C ( \vec{r}_{1} - \vec{r}_{2} ,t_{1} - t_{2} ) = {}_{f} \langle \vec{r}_{2} ,t_{2} | \vec{r}_{1} ,t_{1} \rangle_{f}`$. Evaluate $`C ( \vec{r} ,t )`$ for a spacelike separation: $`| \vec{r} | >t`$.

Suppose we interpret $`| \vec{r}_{2} ,t_{2} | \vec{r}_{1} ,t_{1} \rangle_{f} |^{2}`$ as the probability for the particle originally at $`\vec{r}_{1}`$ at time $`t_{1}`$ to transition to $`\vec{r}_{2}`$ at time $`t_{2}`$. Would the propagation be causal (_i.e._ confined to the forward light-cone)?

<a id="note"></a>**Note:** The above parts suggest that it is _not_ sensible to interpret the state determined from part (a) describing a particle localized at $`\vec{r}`$ at time $`t`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Compare your resulting state $`| \vec{r} ,t \rangle_{f}`$ in part (a) with the state

<a id="eq-17"></a>

```math
| x \rangle \equiv \phi ( x ) | 0 \rangle \qquad \text{(17)}
```

where $`x = ( \vec{x} ,t )`$. Are the states $`| x \rangle`$ perfectly localized? Show that $`| x \rangle`$ is Lorentz covariant, i.e.

<a id="eq-18"></a>

```math
U_{\Lambda} | x \rangle = | \Lambda x \rangle . \qquad \text{(18)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>Consider a state

<a id="eq-19"></a>

```math
| \Psi \rangle = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} h ( \vec{k} ) | k \rangle \qquad \text{(19)}
```

with the corresponding “wave function” defined as

<a id="eq-20"></a>

```math
\Psi ( x ) = \langle 0 | \phi ( x ) | \Psi \rangle . \qquad \text{(20)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset03.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset03.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

Find $`h ( \vec{k} )`$ so that at $`t = 0`$, the single-particle wave function $`\Psi ( \vec{x} )`$ (as defined in lecture) corresponding to $`| \Psi \rangle`$ is a Gaussian wave packet center around $`\vec{x}_{0}`$ with width $`a`$, and momentum $`\vec{p}`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**Normal ordering and smeared fields (25 points)**<br>
Consider the free real scalar field theory discussed in lectures.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>First show that

<a id="eq-21"></a>

```math
\langle 0 | \phi ( \vec{x} ,t ) | 0 \rangle = 0 . \qquad \text{(21)}
```

Evaluate the vacuum expectation value

<a id="eq-22"></a>

```math
\sigma^{2} \equiv \left\langle 0 | \phi^{2} ( \vec{x} ,t ) | 0 \right\rangle . \qquad \text{(22)}
```

Express $`\sigma^{2}`$ as an integral over a single variable and show that the integral is divergent.

This result tells you that the vacuum is not empty! While the expectation value of $`\phi`$ is zero, the fluctuations of $`\phi`$, as measured by $`\sigma^{2}`$, are nonzero, and in fact are infinitely large. This is a reflection of that a QFT has an infinite number of degrees of freedom.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>The general philosophy of QFT is to regard operators like $`\phi^{2} ( \vec{x} ,t )`$ as “bad” operators. One then introduces “good” operators which do not suffer divergences, a procedure often referred to as renormalization. One way to remove the divergence in part (a) is to introduce normal ordered operators. The rule of normal ordering is that whenever you see products of $`a_{\vec{k}}`$’s and $`a_{\vec{k}}^{\dagger}`$’s move all the $`a_{\vec{k}}`$’s to the right of $`a_{\vec{k}}^{\dagger}`$’s. We denote the normal ordered version of an operator $`\mathcal{O}`$ by : $`\mathcal{O}`$ :. For example,

<a id="eq-23"></a>

```math
: a_{\vec{k}_{1}} a_{\vec{k}_{2}}^{\dagger} a_{\vec{k}_{3}} a_{\vec{k}_{4}}^{\dagger} : = a_{\vec{k}_{2}}^{\dagger} a_{\vec{k}_{4}}^{\dagger} a_{\vec{k}_{1}} a_{\vec{k}_{3}} . \qquad \text{(23)}
```

Express normal ordered operator : $`\phi^{2} ( \vec{x} ,t )`$ : in terms of $`a_{\vec{k}}`$ and $`a_{\vec{k}}^{\dagger}`$. Show that $`\langle 0 | : \phi^{2} ( \vec{x} ,t ) : | 0 \rangle = 0`$ and

<a id="eq-24"></a>

```math
\phi^{2} ( \vec{x} ,t ) = : \phi^{2} ( \vec{x} ,t ) : + \sigma^{2} \mathbf{1} \qquad \text{(24)}
```

where **1** is the identity operator.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Another way to introduce “good” operators is to consider the “smeared” field

<a id="eq-25"></a>

```math
\tilde{\phi}(\vec{x},t) \equiv N \int d^3y \, \phi(\vec{y},t) \, e^{-\frac{(\vec{x}-\vec{y})^2}{a^2}}, \quad N = \frac{1}{\pi^{\frac{3}{2}}a^3} \; . \qquad \text{(25)}
```

The definition is motivated from the fact that the divergence in part (a) comes from having two $`\phi`$’s at the same spacetime point. In (25) we thus<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_pset03.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p5" href="pdf/mit8_323_s23_pset03.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></span> “smear” (or average) $`\phi`$ in a region of radius $`a . N`$ is a normalization factor, chosen so that

<a id="eq-26"></a>

```math
\lim_{a \to 0} \tilde{\phi} ( \vec{x} ,t ) = \phi ( \vec{x} ,t ) . \qquad \text{(26)}
```

Show that

<a id="eq-27"></a>

```math
\left\langle 0 | \tilde{\phi} ( \vec{x} ,t ) | 0 \right\rangle = 0 . \qquad \text{(27)}
```

Now consider the fluctuation of $`\tilde{\phi}`$

<a id="eq-28"></a>

```math
\tilde{\sigma}^{2} \equiv \left\langle 0 \middle| \tilde{\phi}^{2} ( \vec{x} ,t ) \middle| 0 \right\rangle . \qquad \text{(28)}
```

Express $`\tilde{\sigma}^{2}`$ as an integral over a single variable and show that it is finite.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Without evaluating the integral in part (c), show that in the limits of small $`a`$ and large $`a`$, the leading term in $`\tilde{\sigma}^{2}`$ may be written as

<a id="eq-29"></a>

```math
\tilde{\sigma}^{2} \approx \alpha a^{\gamma} \qquad \text{(29)}
```

and calculate $`\alpha`$ and $`\gamma`$ for each of these two limits. You should discover that at large $`a`$ the average field approaches a classical variable whereas at small $`a`$ it is dominated by fluctuations.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**Correlation functions for a complex scalar (15 points)**<br>
Consider a theory of a complex scalar field $`\phi`$ which is invariant under a phase rotation of $`\phi`$. The unitary operator $`U_{\alpha}`$ generating a phase rotation is written in (5). We also assume that the vacuum of the theory is invariant under the phase rotation,<sup><a id="fnref-1-1" href="#fn-1-1">1</a></sup>

<a id="eq-30"></a>

```math
U_{\alpha} | 0 \rangle = | 0 \rangle . \qquad \text{(30)}
```

The theory can be interacting. That is, in this problem, you should _not_ use the mode expansion for $`\phi`$ discussed in lecture which applies only to a free field theory.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that

<a id="eq-31"></a>

```math
U_{\alpha} \phi ( x ) U_{\alpha}^{\dagger} = e^{i\alpha} \phi ( x ) , \quad U_{\alpha} \phi^{*} ( x ) U_{\alpha}^{\dagger} = e^{- i\alpha} \phi^{*} ( x ) . \qquad \text{(31)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that

<a id="eq-32"></a>

```math
\langle 0 | \phi ( x ) \phi ( x^{\prime} ) | 0 \rangle = 0 . \qquad \text{(32)}
```

</div>

</div>

<div class="footnote" style="font-size:0.85em"><hr class="footnote" align="left" width="46%" style="width:46%;height:1px;border:0;margin:1.2em auto 0.7em 0;background:currentColor;opacity:0.6">

<a id="fn-1-1"></a>**1.** Note that it is possible that the Lagrangian is invariant under phase rotations, but the vacuum is not. The phenomenon is normally referred to as “spontaneous symmetry breaking,” a subject of QFT III. This happens, e.g. in superluids and superconductors, whose many fascinating properties arise from spontaneous symmetry breaking. [↩](#fnref-1-1)

</div>

<div align="right"><a href="pdf/mit8_323_s23_pset03.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset03.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Now consider a general $`n`$-point function of products of $`\phi`$’s and $`\phi^{\dagger}`$’s inserted at different spacetime points between the vacuum, i.e.

<a id="eq-33"></a>

```math
\left\langle 0 | \phi ( x_{1} ) \cdots \phi^{\dagger} ( x_{i} ) \cdots \phi_{n} ( x_{n} ) | 0 \right\rangle . \qquad \text{(33)}
```

Show that the above quantity vanishes whenever the numbers of $`\phi`$’s and $`\phi^{\dagger}`$’s are not the same.

</div>


---

[← Problem Set 2 Solutions](42-problem-set-2-solutions.md) · [Contents](00-contents.md) · [Problem Set 3 Solutions →](44-problem-set-3-solutions.md)
