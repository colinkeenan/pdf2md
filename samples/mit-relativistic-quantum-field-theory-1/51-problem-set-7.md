[← Problem Set 6 Solutions](50-problem-set-6-solutions.md) · [Contents](00-contents.md) · [Problem Set 7 Solutions →](52-problem-set-7-solutions.md)

---

# Problem Set 7

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-7"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset07.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 7

Mar. 21, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 3

<a id="notes"></a>**Notes:**

- Conventions of $`\gamma`$ matrices:

  <a id="eq-1"></a>

  ```math
  \{ \gamma^{\mu} ,\gamma^{\nu} \} = 2 \eta^{\mu \nu} , \quad ( \gamma^{\mu} )^{\dagger} = \gamma^{0} \gamma^{\mu} \gamma^{0} \qquad \text{(1)}
  ```

- The Dirac equation has the form

  <a id="eq-2"></a>

  ```math
  ( \gamma^{\mu} \partial_{\mu} - m ) \psi = 0 . \qquad \text{(2)}
  ```

- A possible choice for gamma matrices is

  <a id="eq-3"></a>

  ```math
  \gamma^{0} = \begin{pmatrix} 0 & i \\ i & 0 \end{pmatrix} , \quad \gamma^{i} = \begin{pmatrix} 0 & - i\sigma^{i} \\ i\sigma^{i} & 0 \end{pmatrix} . \qquad \text{(3)}
  ```

<a id="problem-set-7"></a>**Problem Set 7**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**Momentum conservation (10 points)**<br>
Consider an interacting field theory of real scalar $`\phi`$. Assume that the theory is translation invariant. Introduce the Fourier transform of

<a id="eq-4"></a>

```math
G_{n} ( x_{1} , \cdots x_{n} ) = \langle \Omega | T\phi ( x_{1} ) \cdots \phi ( x_{n} ) | \Omega \rangle \qquad \text{(4)}
```

as

<a id="eq-5"></a>

```math
\tilde{G}_{n} ( p_{1} ,p_{2} , \cdots ,p_{n} ) = \int d^{4} x_{1} \cdots d^{4} x_{n} e^{- i \sum_{i = 1}^{n} p_{i} \cdot x_{i}} G_{n} ( x_{1} , \cdots x_{n} ) . \qquad \text{(5)}
```

Show that

<a id="eq-6"></a>

<!-- pdf2md:fix \tilde{G}_{n} ( p_{1} ,p_{2} , \cdots ,p_{n} ) \propto ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + p_{2} + \cdots p_{n} ) . \qquad \text{(6)} -->

```math
\tilde{G}_{n} ( p_{1} ,p_{2} , \cdots ,p_{n} ) \propto ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + p_{2} + \cdots p_{n} ) . \qquad \text{(6)}
```

<a id="note"></a>_Note:_ Recall $`G_{n} ( p_{1} ,p_{2} , \cdots ,p_{n} )`$ discussed in lecture is defined as

<a id="eq-7"></a>

<!-- pdf2md:fix \tilde{G}_{n} ( p_{1} ,p_{2} , \cdots ,p_{n} ) \equiv ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + p_{2} + \cdots p_{n} ) G_{n} ( p_{1} ,p_{2} , \cdots ,p_{n} ) . \qquad \text{(7)} -->

```math
\tilde{G}_{n} ( p_{1} ,p_{2} , \cdots ,p_{n} ) \equiv ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + p_{2} + \cdots p_{n} ) G_{n} ( p_{1} ,p_{2} , \cdots ,p_{n} ) . \qquad \text{(7)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset07.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset07.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Feynman rules for a complex scalar field (20 points)**<br>
For a complex scalar field, particle and antiparticle are distinct, which we can think of as positively and negatively charged. The Feynman rules must distinguish them. We can make the distinction by including an arrow for each propagator indicating the flow of charge. Note that this is different from the arrows for momentum flows which we sometimes draw. The directions of “momentum” arrows are completely arbitrary, while those of the “charge” arrows in a diagram are not and should reflect charge conservation. _For a particle it is customary to point the arrow away from the external point in the initial state, and toward the external point in the final state._ For an antiparticle, the direction is reversed. The charge arrows for propagators of the rest of a diagram then follow from charge conservation.

In order to avoid two kinds of arrows, we can simply align momentum arrows with the charge ones.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Consider a complex scalar field theory

<a id="eq-8"></a>

```math
\mathcal{L} = - \partial_{\mu} \phi \partial^{\mu} \phi^{*} - m^{2} \phi^{*} \phi - \frac{\lambda}{4} ( \phi^{*} \phi )^{2} . \qquad \text{(8)}
```

Write down the momentum space Feynman rules for this theory.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Draw the _connected_ diagrams for the _scattering amplitude_ of the process

<a id="eq-9"></a>

```math
\phi + \bar{\phi} \to \phi + \bar{\phi} \qquad \text{(9)}
```

to order <span class="fix" data-was="&#36;&#96;O ( \lambda^{2} )&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} ( \lambda^{2} )`$</span>, where $`\phi`$ and $`\bar{\phi}`$ denote particle and antiparticle respectively. You only need to draw the diagrams.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Now suppose $`\phi`$ interacts with a real field $`\chi`$ via

<a id="eq-10"></a>

```math
\mathcal{L}_{I} = \lambda^{\prime} \chi \partial^{\mu} \phi^{*} \partial_{\mu} \phi . \qquad \text{(10)}
```

i.e. the full Lagrangian is the sum of (8) and (10) plus a free theory part for $`\chi`$. Suppose $`\chi`$ has mass $`M`$. Use a solid line for the $`\phi`$ propagator and a dashed line for the $`\chi`$ propagator. Write down the momentum space Feynman rules for the full theory.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Suppose both <span class="fix" data-was="&#36;&#96;\lambda ,\lambda^{\prime} \sim O ( \epsilon )&#96;&#36;" data-to="improve" data-by="Claude">$`\lambda ,\lambda^{\prime} \sim \mathcal{O} ( \epsilon )`$</span> with $`\epsilon`$ a small parameter. Draw all the _connected_ diagrams for the amplitude of the decay process

<a id="eq-11"></a>

```math
\chi \to \phi + \bar{\phi} \qquad \text{(11)}
```

to order <span class="fix" data-was="&#36;&#96;O ( \epsilon^{2} )&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} ( \epsilon^{2} )`$</span>.

<div align="right"><a href="pdf/mit8_323_s23_pset07.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset07.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**Higgs production at LHC (10 points + 10 bonus points)**<br>
At LHC people collides a proton with a proton at very high energies. Each proton contains a number of quarks and gluons. So collisions of protons can also be considered as collisions of gluons. Here we consider a baby version of the Standard Model which contains three types of scalar fields:

- real gluon field $`g`$. Use a wavy line to denote its propagator.

- _complex_ quark field $`q`$ (quark and antiquark are different). Use a solid line to denote its propagator. Remember the arrow!

- real Higgs field $`H`$. Use a dashed line to denote its propagator.

Suppose the interaction part of the theory is given by

<a id="eq-12"></a>

```math
\mathcal{L}_{I} = \lambda_{1} gq^{\dagger} q + \lambda_{2} Hq^{\dagger} q. \qquad \text{(12)}
```

Note that there is no direct coupling between gluon $`g`$ and Higgs $`H`$. You can assume that couplings $`\lambda_{1} ,\lambda_{2}`$ are small and of comparable strength.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>The dominant channel for Higgs production at LHC is the so-called gluon fusion process, which can be schematically written as

<a id="eq-13"></a>

```math
g + g \to H \qquad \text{(13)}
```

Draw the leading Feynman diagram(s) for (13).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>**Bonus problem (10 pts):** Another channel for Higgs production is

<a id="eq-14"></a>

```math
g + g \to H + q + \bar{q} \qquad \text{(14)}
```

where $`\bar{q}`$ denotes antiquark. Draw the leading Feynman diagram(s) for such a process.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**Properties of gamma matrices (25 points)**<br>
Without resorting to a particular representation, prove the following identities

```math
( a ) \operatorname{Tr} \gamma^{\mu} = 0 .
```

```math
( b ) \operatorname{Tr} ( \gamma^{\mu} \gamma^{\nu} ) = 4 \eta^{\mu \nu} .
```

```math
( c ) \operatorname{Tr} ( \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda} ) = 0 .
```

```math
( d ) {p\!\!\!/} {q\!\!\!/} = 2 p \cdot q - {q\!\!\!/} {p\!\!\!/} = p \cdot q - 2 i \Sigma^{\mu \nu} p_{\mu} q_{\nu} .
```

```math
( e ) \gamma^{\mu} {p\!\!\!/} \gamma_{\mu} = - 2 {p\!\!\!/}
```

where we have defined

<a id="eq-15"></a>

```math
{p\!\!\!/} \equiv p_{\mu} \gamma^{\mu} , \quad \Sigma^{\mu \nu} \equiv \frac{i}{4} [ \gamma^{\mu} ,\gamma^{\nu} ] . \qquad \text{(15)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset07.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset07.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">5. </span>**Conserved “probability” current of the Dirac equation (15 points)** Starting from the Dirac equation (2),

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>show that one can construct a current $`j^{\mu}`$ which is conserved

<a id="eq-16"></a>

```math
\partial_{\mu} j^{\mu} = 0 . \qquad \text{(16)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that $`j^{\mu}`$ you constructed is real.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Show that by choosing the overall sign of $`j^{\mu}`$, the zeroth component of $`j^{\mu}`$

<a id="eq-17"></a>

```math
\rho \equiv j^{0} \qquad \text{(17)}
```

can be made to be positive definite.

</div>

</div>


---

[← Problem Set 6 Solutions](50-problem-set-6-solutions.md) · [Contents](00-contents.md) · [Problem Set 7 Solutions →](52-problem-set-7-solutions.md)
