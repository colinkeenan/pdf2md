[← Problem Set 8 Solutions](54-problem-set-8-solutions.md) · [Contents](00-contents.md) · [Problem Set 9 Solutions →](56-problem-set-9-solutions.md)

---

# Problem Set 9

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-9"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset09.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 9

Apr. 11, 2023

$`\bullet`$ Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

$`\bullet`$ Peskin & Schroeder Chap. 3

<a id="notes"></a>**Notes: conventions and some useful formulae**

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">1. </span>Conventions of $`\gamma`$ matrices:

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

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">2. </span>The Dirac equation has the form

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

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">3. </span>A spinor $`\psi`$ transforms under a Lorentz transformation $`\Lambda`$ as

<a id="eq-5"></a>

```math
\psi_{\alpha}^{\prime} ( x^{\prime} ) = S_{\alpha}{}^{\beta} ( \Lambda ) \psi_{\beta} ( x ) , \quad x^{\prime \mu} = \Lambda^{\mu}{}_{\nu} x^{\nu} \qquad \text{(5)}
```

with $`\mu`$

<a id="eq-6"></a>

<!-- pdf2md:fix \Lambda^{\mu}{}_{\nu} = \left( e^{- \tfrac{i}{2} \omega_{\lambda \rho} \mathcal{J}^{\lambda \rho}} \right)_{\nu} , \quad S ( \Lambda ) = e^{- \tfrac{i}{2} \omega_{\lambda \rho} \Sigma^{\lambda \rho}} , \qquad \text{(6)} -->

```math
\Lambda^{\mu}{}_{\nu} = \left( e^{- \tfrac{i}{2} \omega_{\lambda \rho} \mathcal{J}^{\lambda \rho}} \right)^{\mu}{}_{\nu} , \quad S ( \Lambda ) = e^{- \tfrac{i}{2} \omega_{\lambda \rho} \Sigma^{\lambda \rho}} , \qquad \text{(6)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The upper index μ behind the bracket was missing.

and

<a id="eq-7"></a>

```math
(\mathcal{J}^{\lambda\rho})^{\mu}_{\nu} = i \left( \eta^{\lambda\mu} \delta^{\rho}_{\nu} - \eta^{\rho\mu} \delta^{\lambda}_{\nu} \right), \qquad \Sigma^{\lambda\rho} = \frac{i}{4} [\gamma^{\lambda}, \gamma^{\rho}] . \qquad \text{(7)}
```

Also note

<a id="eq-8"></a>

```math
S ( \Lambda ) \gamma^{\mu} S^{- 1} ( \Lambda ) = ( \Lambda^{- 1} )^{\mu}{}_{\nu} \gamma^{\nu} . \qquad \text{(8)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset09.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset09.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">4. </span>$`u_{s} ( \vec{k} ) e^{ik \cdot x}`$ and $`v_{s} ( \vec{k} ) e^{- ik \cdot x} , s = 1 ,`$ 2 denote respectively a basis of positive and negative energy solutions to the Dirac equation, with $`k^{2} = - m^{2}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">5. </span>We normalize $`u_{s} ( \vec{k} )`$ and $`v_{s} ( \vec{k} )`$ as

<a id="eq-9"></a>

```math
\bar{u}_{r} ( \vec{k} ) u_{s} ( \vec{k} ) = 2 mi\delta_{rs} , \quad \bar{v}_{r} ( \vec{k} ) v_{s} ( \vec{k} ) = - 2 mi\delta_{rs} . \qquad \text{(9)}
```

$`u_{s} ( \vec{k} )`$ and $`v_{s} ( \vec{k} )`$ are orthogonal

<a id="eq-10"></a>

```math
\bar{u}_{r} ( \vec{k} ) v_{s} ( \vec{k} ) = 0 , \quad \bar{v}_{r} ( \vec{k} ) u_{s} ( \vec{k} ) = 0 . \qquad \text{(10)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">6. </span>With normalization (9), we have

<a id="eq-11"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) u_{s} ( \vec{k} ) = 2 E\delta_{rs} , \quad v_{r}^{\dagger} ( \vec{k} ) v_{s} ( \vec{k} ) = 2 E\delta_{rs} , \qquad \text{(11)}
```

and the orthogonal relations (10) can also be written as

<a id="eq-12"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) v_{s} ( - \vec{k} ) = 0 , \quad v_{r}^{\dagger} ( \vec{k} ) u_{s} ( - \vec{k} ) = 0 . \qquad \text{(12)}
```

These relations are valid for any choices of basis and any representation of gamma matrices once the normalizations are fixed as in (9).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">7. </span>With normalization (9), one can also show that

<a id="eq-13"></a>

```math
\Lambda_{+} ( \vec{k} ) = \sum_{s = 1 , 2} u_{s} ( \vec{k} ) \otimes \bar{u}_{s} ( \vec{k} ) = i ( i {k\!\!\!/} + m ) , \qquad \text{(13)}
```

<a id="eq-14"></a>

```math
\Lambda_{-} ( \vec{k} ) = \sum_{s = 1 , 2} v_{s} ( \vec{k} ) \otimes \bar{v}_{s} ( \vec{k} ) = - i ( - i {k\!\!\!/} + m ) . \qquad \text{(14)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">8. </span>An operator solution $`\psi ( x )`$ to the Dirac equation can be expanded as

<a id="eq-15"></a>

```math
\psi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left[ a_{\vec{k}}^{( s )} u_{s} ( \vec{k} ) e^{ik \cdot x} + \left( c_{\vec{k}}^{( s )} \right)^{\dagger} v_{s} ( \vec{k} ) e^{- ik \cdot x} \right] . \qquad \text{(15)}
```

where the operators $`a_{\vec{k}}^{( s )} , ( a_{\vec{k}}^{( s )} )^{\dagger}`$ and $`c_{\vec{k}}^{( s )} , ( c_{\vec{k}}^{( s )} )^{\dagger}`$ satisfy the relations

<a id="eq-16"></a>

```math
\{ a_{\vec{k}}^{( r )} , ( a_{\vec{k}^{\prime}}^{( s )} )^{\dagger} \} = \{ c_{\vec{k}}^{( r )} , ( c_{\vec{k}^{\prime}}^{( s )} )^{\dagger} \} = \delta_{rs} ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}^{\prime} ) , \qquad \text{(16)}
```

<a id="eq-17"></a>

```math
\{ a_{\vec{k}}^{( r )} ,a_{\vec{k}^{\prime}}^{( s )} \} = \{ c_{\vec{k}}^{( r )} ,c_{\vec{k}^{\prime}}^{( s )} \} = 0 . \qquad \text{(17)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">9. </span>In the chiral representation, the gamma matrices are given by

<a id="eq-18"></a>

```math
\gamma^{0} = \begin{pmatrix} 0 & i \\ i & 0 \end{pmatrix} , \quad \gamma^{i} = \begin{pmatrix} 0 & - i\sigma^{i} \\ i\sigma^{i} & 0 \end{pmatrix} . \qquad \text{(18)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset09.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset09.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">10. </span>In this course we will not be able to talk about applications of Majorana fermions, which have played important roles in models for neutrinos. During the last decade, it has also received wide interests in condensed matter physics and quantum computing as a possible avenue for topological quantum computing. Ettore Majorana came up with the idea of Majorana fermions in 1937, at the age of 31. Less than one year later he mysteriously disappeared; he boarded a ship from Palermo to Naples, but never got off it.

Fermi once said:

“There are several categories of scientists in the world; those of second or third rank do their best but never get very far. Then there is the first rank, those who make important discoveries, fundamental to scientific progress. But then there are the geniuses, like Galilei and Newton. Majorana was one of these.” You can read more about Majorana at:

[http://www.ccsem.infn.it/em/EM\_genius\_and\_mystery.pdf](http://www.ccsem.infn.it/em/EM_genius_and_mystery.pdf).

</div>

<a id="problem-set-9"></a>**Problem Set 9**

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">1. </span>**Some identities (10 points)**<br>
Define $`\gamma^{5}`$ as

<a id="eq-19"></a>

```math
\gamma^{5} = i\gamma^{0} \gamma^{1} \gamma^{2} \gamma^{3} . \qquad \text{(19)}
```

Show that it has the following properties:

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>$`( \gamma^{5} )^{\dagger} = \gamma^{5}`$ and $`( \gamma^{5} )^{2} = 1`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>$`\{ \gamma^{5} ,\gamma^{\mu} \} = 0 \text{ and } \operatorname{Tr} \gamma^{5} = 0`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">2. </span>**Feynman propagator for Dirac spinors (10 points)**<br>
Show that the Feynman Green function

<a id="eq-20"></a>

```math
D_{F}^{\alpha \beta} ( x - y ) \equiv \left\langle 0 | T\psi_{\alpha} ( x ) \bar{\psi}_{\beta} ( y ) | 0 \right\rangle = i ( {\partial\!\!\!/} + m )_{\alpha \beta} G_{F} ( x - y ) \qquad \text{(20)}
```

where $`G_{F}`$ is the Feynman propagator for a free complex scalar of the same mass $`m`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">3. </span>**Chiral and Majorana fermions (50 points)**<br>
In this problem we consider the chiral representation (18), and write a Dirac spinor $`\psi`$ in terms of two chiral spinors $`\psi_{L}`$ and $`\psi_{R}`$ as

<a id="eq-21"></a>

```math
\psi = \begin{pmatrix} \psi_{L} \\ \psi_{R} \end{pmatrix} . \qquad \text{(21)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset09.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset09.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that under a rotation with parameters $`\omega_{ij} = \epsilon_{ijk} \theta_{k} , \psi_{L,R}`$ transform as

<a id="eq-22"></a>

```math
\psi_{L}^{\prime} ( x^{\prime} ) = e^{\tfrac{i}{2} \vec{\theta} \cdot \vec{\sigma}} \psi_{L} ( x ) , \quad \psi_{R}^{\prime} ( x^{\prime} ) = e^{\tfrac{i}{2} \vec{\theta} \cdot \vec{\sigma}} \psi_{R} ( x ) . \qquad \text{(22)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that under a boost with parameters $`\omega_{0 i} = \beta_{i} , \psi_{L,R}`$ transform as

<a id="eq-23"></a>

```math
\psi_{L}^{\prime} ( x^{\prime} ) = e^{- \tfrac{1}{2} \vec{\beta} \cdot \vec{\sigma}} \psi_{L} ( x ) , \quad \psi_{R}^{\prime} ( x^{\prime} ) = e^{\tfrac{1}{2} \vec{\beta} \cdot \vec{\sigma}} \psi_{R} ( x ) . \qquad \text{(23)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>The Lagrangian density for the Dirac theory contains a mass term of the form

<a id="eq-24"></a>

```math
\mathcal{L} = \cdots + im \bar{\psi} \psi = \cdots + im ( \psi_{L}^{\dagger} \psi_{R} + \psi_{R}^{\dagger} \psi_{L} ) . \qquad \text{(24)}
```

Using the transformations of parts (a) and (b) show that the above mass term is Lorentz invariant, while a term of the form

<a id="eq-25"></a>

```math
m\psi_{L}^{\dagger} \psi_{L} \quad \text{ or } \quad m\psi_{R}^{\dagger} \psi_{R} \qquad \text{(25)}
```

is not.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>The discussion in part (c) might give the impression that it is not possible to write down a mass term with $`\psi_{L}`$ or $`\psi_{R}`$ alone. In fact, it is possible, with a bit more sophistication. For this purpose, first show that

<a id="eq-26"></a>

```math
\sigma^{2} \vec{\sigma} \sigma^{2} = - \vec{\sigma}^{*} . \qquad \text{(26)}
```

From the above equation show that $`\sigma^{2} \psi_{L}^{*}`$ transforms under Lorentz transformation in the same way as $`\psi_{R}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>From the observation of part (d), construct a mass term using $`\psi_{L}`$ alone, which is both Lorentz invariant and real. (This mass term is called the Majorana mass term for reasons which will be clear in problem 4.)<br>
Show that the mass term is _identically_ zero if $`\psi_{L}`$ consists of ordinary functions, while it is nonzero if $`\psi_{L}`$ are anti-commuting variables.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(f) </span>Now write down a Lorentz invariant full action using $`\psi_{L}`$ alone which includes both kinetic and mass terms. Write down equations of motion.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(g) </span>Does the theory of part (f) has a conserved charge? Argue such a theory can only describe neutral particles (thus cannot be a theory of electron).

</div>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em;text-align:right;padding-right:0.3em;box-sizing:border-box">4. </span>**Majorana fermions (10 points)**<br>
In the Majorana representation, $`\gamma^{\mu}`$ are real and thus $`\psi`$ can be chosen to be real. Such a spinor is call a Majorana spinor. This has important physical consequences. Upon quantization, being real, a Majorana particle should not have an anti-particle (or equivalently it is its own anti-particle).

<div align="right"><a href="pdf/mit8_323_s23_pset09.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset09.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

We discussed in lecture that the concept of a Majorana spinor can be generalized to any representation of $`\gamma`$, if we could find a matrix $`B`$ satisfying

<a id="eq-27"></a>

```math
B\gamma^{\mu} B^{- 1} = \gamma^{\mu *} , \qquad \text{(27)}
```

and the Majorana condition is

<a id="eq-28"></a>

```math
\psi^{*} = B\psi . \qquad \text{(28)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>In lecture we showed that in the chiral representation (18) we can choose $`B = \gamma^{2}`$. Solve the Majorana condition (28) in the chiral representation. Show that in this representation a Majorana spinor $`\psi`$ can be expressed in terms of $`\psi_{L}`$ alone.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Plug in the expression (in terms of $`\psi_{L}`$) for Majorana $`\psi`$ you obtained in part (a) into the Dirac action. Show that it reduces to the action you found in part 3(f)! (That is why the mass term you found in part 3(e) is called the Majorana mass term.)

</div>

</div>


---

[← Problem Set 8 Solutions](54-problem-set-8-solutions.md) · [Contents](00-contents.md) · [Problem Set 9 Solutions →](56-problem-set-9-solutions.md)
