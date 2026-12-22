[← Problem Set 7](51-problem-set-7.md) · [Contents](00-contents.md) · [Problem Set 8 →](53-problem-set-8.md)

---

# Problem Set 7 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_07sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-7-solutions"></a>8.323 Problem Set 7 Solutions

**April 4th, 2023**

</div>

## <a id="s-question-1-momentum-conservation-10-points"></a>Question 1: Momentum Conservation (10 points)

Consider an interacting field theory of a real scalar $`\phi`$. Assume that the theory is translation invariant. Introduce the Fourier transform of

```math
G_{n} ( x_{1} ,\dots ,x_{n} ) = \langle \text{ ΩT } \phi ( x_{1} ) \cdots \phi ( x_{n} ) | \Omega \rangle
```

```math
\tilde{G}_{n} ( p_{1} ,\dots ,p_{n} ) = \int d^{4} x_{1} \cdots d^{4} x_{n} e^{- i \sum_{i} p_{i} \cdot x_{i}} G_{n} ( x_{1} ,\dots x_{n} )
```

Show that

```math
\tilde{G}_{n} ( p_{1} ,\dots ,p_{n} ) \propto ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + \cdots + p_{n} )
```

The idea is to use translation invariance to remove the $`x_{1}`$ dependence in $`G_{n}`$, so taking its Fourier transform gives aWe compute:$`\delta`$-function when integrating over $`x_{1}`$.

```math
\tilde{G}_{n} ( p_{1} ,\dots ,p_{n} ) = \int d^{4} x_{1} \cdots d^{4} x_{n} e^{- i \sum_{i = 1}^{n} p_{i} \cdot x_{i}} G_{n} ( x_{1} ,x_{2} ,\dots ,x_{n} )
```

```math
= \int d^{4} x_{1} d^{4} x_{2} \cdots d^{4} x_{n} e^{- i \sum_{i = 1}^{n} p_{i} \cdot x_{i}} G_{n} ( 0 ,x_{2} - x_{1} ,\dots ,x_{n} - x_{1} )
```

```math
= \int d^{4} x_{1} d^{4} x_{2}^{\prime} \cdots d^{4} x_{n}^{\prime} e^{- ix_{1} \cdot p_{1}} e^{- i \sum_{i = 2}^{n} ( x_{i}^{\prime} + x_{1} ) \cdot p_{i}} G_{n} ( 0 ,x_{2}^{\prime} ,\dots ,x_{n}^{\prime} )
```

```math
= \int d^{4} x_{2}^{\prime} \cdots d^{4} x_{n}^{\prime} e^{- i \sum_{i = 2}^{n} x_{i}^{\prime} \cdot p_{i}} G ( 0 ,x_{2}^{\prime} ,\dots ,x_{n}^{\prime} ) \int d^{4} x_{1} e^{- ix_{1} \cdot \sum_{i = 1}^{n} p_{i}}
```

```math
= ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + \cdots + p_{n} ) \tilde{G}^{\prime} ( p_{2} ,\dots p_{n} )
```

In the second line we use translation invariance of the correlator. In the third line we change variables $`x^{\prime} = x_{i} - x_{1}`$ for $`i \geq 2`$. In the last line we define $`G^{\prime} ( x_{2} ,\dots ,x_{n} ) : = G ( 0 ,x_{2} ,\dots ,x_{n} )`$ and $`\tilde{G}^{\prime} ( p_{2} ,\dots ,p_{n} )`$ its Fourier transform. We see that integrating over the $`{}^{i} \quad x_{1}`$-dependence has given us the desired $`\delta`$-function.

<div align="right"><a href="pdf/mit8_323_s23_pset_07sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_07sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

## <a id="s-question-2-feynman-rules-for-a-complex-scalar-field-20-points"></a>Question 2: Feynman Rules for a Complex Scalar Field (20 points)

For a complex scalar field particles and antiparticles are distinct, which we can think of as positively and negatively charged. The Feynman rules must distinguish them. We can make the distinction by including an arrow for each propagator indicating the flow of charge (note that this is separate from arrows indicating the flow of momentum, which are arbitrary). For a particle it is customary to point the arrow away from the external point in the initial state, and towards the external point in the final state. For an antiparticle, the direction is reversed. The charge arrows for propagators of the rest of a diagram then follow from charge conservation.

In order to avoid 2 kinds of arrows, we can simply align momentum arrows with the charge ones.

(a) Consider a complex scalar field theory

```math
\mathcal{L} = - \partial_{\mu} \phi \partial^{\mu} \phi^{*} - m^{2} \phi^{*} \phi - \frac{\lambda}{4} ( \phi^{*} \phi )^{2}
```

Write down the momentum space Feynman rules for this theory.

There are 2 Feynman rules: the propagator and a 4-point vertex. These correspond to the quadratic and 4th order terms in $`\mathcal{L}`$.

![Figure 1 (p. 2)](images/mit8_323_s23_pset_07sol-fig-p002-1.png)

_Figure 1 (p. 2)_

<!-- pdf2md:fix \phi \frac{- i}{p^{2} + m^{2} - i\epsilon} \phi \quad - i\lambda -->

```math
\begin{array}{c} \phi \longrightarrow \phi \\ \dfrac{- i}{p^{2} + m^{2} - i\epsilon} \end{array} \qquad \qquad - i\lambda
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** These are the labels of two drawings: the propagator, a line with an arrow drawn from φ to φ with its value under it, and the value −iλ under the vertex of the figure above. The value had come out between the two φ.

(b) Draw the connected diagrams for the scattering amplitude for the process

```math
\phi + \phi^{*} \to \phi + \phi^{*}
```

to order $`\mathcal{O} ( \lambda^{2} )`$, where $`\phi`$ and $`\phi^{*}`$ denote particle and antiparticle.

We have 1 diagram at order $`\lambda`$. The rest are at order $`\lambda^{2}`$, corresponding to $`s , t , u`$-channel scattering. Note that we also have order $`\lambda^{2}`$ diagrams coming from corrections to the propagator, with loops on any of the 4 external legs, but these can be dropped since only amputated diagrams contribute to scattering amplitudes.

![Figure 2 (p. 2)](images/mit8_323_s23_pset_07sol-fig-p002-2.png)

_Figure 2 (p. 2)_

(c) Now suppose $`\phi`$ interacts with a real field $`\chi`$ via

```math
\mathcal{L}_{I} = \lambda^{\prime} \chi \partial^{\mu} \phi^{*} \partial_{\mu} \phi
```

That is, the full Lagrangian is the sum of the free $`( \phi ,\phi^{*} )`$ theory, the free $`\chi`$ theory, and $`\mathcal{L}_{I}`$. Suppose $`\chi`$ has mass $`M`$. Use a solid line for the $`\phi`$ propagator and a dashed line for the $`\chi`$ propagator. Write down the momentum space Feynman rules for the full theory.

We write down the new Feynman rules, for the $`\chi`$ propagator and the $`\chi \phi^{*} \phi`$ interaction: In the second

<div align="right"><a href="pdf/mit8_323_s23_pset_07sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_07sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

![Figure 3 (p. 3)](images/mit8_323_s23_pset_07sol-fig-p003-1.png)

_Figure 3 (p. 3)_

<!-- pdf2md:fix \begin{aligned} & \quad \chi \quad \chi \\ & \quad \frac{- i}{p^{2} + M^{2} - i\epsilon} \quad - i\lambda^{\prime} p_{1} \cdot p_{2} \end{aligned} -->

```math
\begin{array}{c} \chi \, \text{- - - - -} \, \chi \\ \dfrac{- i}{p^{2} + M^{2} - i\epsilon} \end{array} \qquad \qquad - i\lambda^{\prime} p_{1} \cdot p_{2}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** These are the labels of two drawings: the propagator of χ, a dashed line drawn from χ to χ with its value under it, and the value under the vertex of the figure above.

diagram, the particles $`\phi`$ and $`\phi^{*}`$ have momentum $`p_{1}`$ and $`p_{2}`$, respectively. The Feynman rule comes from writing $`i \mathcal{L}_{I}`$ is momentum space, giving us the factor $`i\lambda^{\prime} ( ip_{1} \cdot p_{2} ) = - i\lambda^{\prime} p_{1} \cdot p_{2}`$.

(d) Suppose both $`\lambda ,\lambda^{\prime} \sim \mathcal{O} ( \epsilon )`$, with $`\epsilon`$ a small parameter. Draw all the connected diagrams to order $`\mathcal{O} ( \epsilon^{2} )`$ for the amplitude of the decay process

```math
\chi \to \phi + \phi^{*}
```

We have 1 diagram at order $`\epsilon`$ given by the 3-point vertex. The rest at order $`\epsilon^{2}`$ come from corrections to the external $`\phi`$-propagators (which do not contribute to the decay process), and the 1-loop correction to the 3-point vertex (shown below).

![Figure 4 (p. 3)](images/mit8_323_s23_pset_07sol-fig-p003-2.png)

_Figure 4 (p. 3)_

<div align="right"><a href="pdf/mit8_323_s23_pset_07sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_07sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

## <a id="s-question-3-higgs-production-at-lhc-10-points-10-bonus"></a>Question 3: Higgs Production at LHC (10 points + 10 bonus)

The LHC collides protons with protons at very high energies. Each proton contains a number of quarks and gluons, so collisions of protons can also be considered as collisions of gluons. Here we consider a baby version of the Standard Model, which contains 3 types of scalar fields:

- Real gluon field $`g`$. Use a wavy line to denote its propagator.

- Complex quark field $`q`$. Use a solid line with an arrow to denote its propagator.

- Real Higgs field $`H`$. Use a dashed line to denote its propagator.

Suppose the interaction part of the theory is given by

```math
\mathcal{L} = \lambda_{1} gq^{\dagger} q + \lambda_{2} Hq^{\dagger} q
```

Note that there is no direct coupling between the gluon $`g`$ and Higgs $`H`$. Assume that the couplings $`\lambda_{1}`$, $`\lambda_{2}`$ are small and of copmarable strength.

(a) The dominant channel of Higgs production at the LHC is gluon fusion, schematically written as

```math
g + g \to H
```

Draw the leading Feynman diagram(s) for this process.

The leading diagrams contribute at order $`\lambda_{1}^{2} \lambda_{2}`$, and are given by the 2 ‘triangle diagrams’ below. These 2 diagrams give equal contributions in our case, but with realistic vector gluons and fermionic quarks, they do not.

![Figure 5 (p. 4)](images/mit8_323_s23_pset_07sol-fig-p004-1.png)

_Figure 5 (p. 4)_

(b) **Bonus.** Another channel for Higgs production is

```math
g + g \to H + q + \bar{q}
```

where $`\bar{q}`$ denotes antiquark. Draw the leading Feynman diagram(s) for this process.

The leading diagrams contribute at order $`\lambda_{1}^{2} \lambda_{2}`$, and there are 6 of them given below.

![Figure 6 (p. 4)](images/mit8_323_s23_pset_07sol-fig-p004-2.png)

_Figure 6 (p. 4)_

<div align="right"><a href="pdf/mit8_323_s23_pset_07sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_07sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

## <a id="s-question-4-properties-of-gamma-matrices-25-points"></a>Question 4: Properties of Gamma Matrices (25 points)

Without resorting to a particular representation, prove the following identities.

```math
( a ) \operatorname{Tr} \gamma^{\mu} = 0
```

The canonical way to do this is define the matrix $`\gamma_{5} = i\gamma_{0} \gamma_{1} \gamma_{2} \gamma_{3} \gamma_{4}`$. Using $`\{ \gamma^{\mu} ,\gamma^{\nu} \} = 2 \eta^{\mu \nu}`$, we immediately have $`\{ \gamma^{\mu} ,\gamma^{5} \} = 0`$ and $`\gamma_{5}^{2} = 1`$.

Now, we compute

```math
\operatorname{Tr} \gamma^{\mu} = \operatorname{Tr} \gamma^{\mu} \gamma^{5} \gamma^{5} = - \operatorname{Tr} \gamma^{5} \gamma^{\mu} \gamma^{5} = - \operatorname{Tr} \gamma^{\mu} \gamma^{5} \gamma^{5} = - \operatorname{Tr} \gamma^{\mu}
```

In the third equality we use that $`\gamma^{5}`$ anticommutes with $`\gamma^{\mu}`$, and in the 4th line we use the cyclicity of the trace. Therefore, $`\operatorname{Tr} \gamma^{\mu} = 0`$.

Note that the same argument goes through with $`\gamma^{5} \gamma^{5}`$ replaced by some $`\gamma_{\rho} \gamma^{\rho}`$ (no sum over $`\rho`$), with $`\rho \neq \mu`$.

```math
( b ) \operatorname{Tr} \gamma^{\mu} \gamma^{\nu} = 4 \eta^{\mu \nu}
```

We compute

```math
\operatorname{Tr} \gamma^{\mu} \gamma^{\nu} = \frac{1}{2} \operatorname{Tr} ( \{ \gamma^{\nu} ,\gamma^{\mu} \} ) = \frac{1}{2} \operatorname{Tr} 2 \eta^{\mu \nu} 𝟙 = 4 \eta^{\mu \nu}
```

In the second equality we use the cyclicity of the trace.

```math
( c ) \operatorname{Tr} \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda} = 0
```

Again we use the $`\gamma^{5}`$ trick in (a):

```math
\operatorname{Tr} \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda} = \operatorname{Tr} \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda} \gamma^{5} \gamma^{5} = ( - 1 )^{3} \operatorname{Tr} \gamma^{5} \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda} \gamma^{5} = - \operatorname{Tr} \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda} \gamma^{5} \gamma^{5} = - \operatorname{Tr} \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda}
```

Therefore $`\operatorname{Tr} \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda} = 0`$. Note that the same argument goes through with $`\gamma^{5} \gamma^{5}`$ replaced by some $`\gamma_{\rho} \gamma^{\rho}`$ (no sum over $`\rho`$), with $`\rho \neq \mu ,\nu ,\lambda`$

(d) $`{p\!\!\!/} {q\!\!\!/} = 2 p \cdot q - {q\!\!\!/} {p\!\!\!/} = p \cdot q - 2 i \Sigma^{\mu \nu} p_{\mu} q_{\nu}`$, where we define $`{p\!\!\!/} = p_{\mu} \gamma^{\nu}`$, and $`\Sigma^{\mu \nu} = \frac{i}{4} [ \gamma^{\mu} ,\gamma^{\nu} ]`$<br>
The first equality follows from contracting both sides of the anticommutation relation $`\gamma^{\mu} \gamma^{\nu} = 2 \eta^{\mu \nu} - \gamma^{\nu} \gamma^{\mu}`$ with $`p_{\mu} q_{\nu}`$. To show the second equality, we use

```math
\gamma^{\mu} \gamma^{\nu} = \frac{1}{2} \{ \gamma^{\mu} ,\gamma^{\nu} \} + \frac{1}{2} [ \gamma^{\mu} ,\gamma^{\nu} ] = \eta^{\mu \nu} - 2 i \Sigma^{\mu \nu}
```

Contracting both sides by $`p_{\mu} q_{\nu}`$ gives the desired result.

```math
( e ) \gamma^{\mu} {p\!\!\!/} \gamma_{\mu} = - 2 {p\!\!\!/}
```

First note that

```math
\gamma^{\mu} \gamma_{\mu} = \eta_{\mu \nu} \gamma^{\mu} \gamma^{\nu} = \frac{1}{2} \eta_{\mu \nu} \{ \gamma^{\mu} ,\gamma^{\nu} \} = \eta_{\mu \nu} \eta^{\mu \nu} 𝟙 = 4 𝟙
```

We thus compute

```math
\gamma^{\mu} \gamma^{\nu} \gamma_{\mu} = - \gamma^{\mu} \gamma_{\mu} \gamma^{\nu} + 2 \gamma^{\mu} \eta_{\mu}{}^{\nu} = - 4 \gamma^{\nu} + 2 \gamma^{\nu} = - 2 \gamma^{\nu}
```

Contracting with $`p_{\nu}`$ gives the desired result.

<div align="right"><a href="pdf/mit8_323_s23_pset_07sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_07sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

## <a id="s-question-5-conserved-probability-current-of-the-driac-equation-15-points"></a>Question 5: Conserved ‘Probability’ Current of the Driac Equation (15 points)

Starting from the Dirac equation

```math
( \gamma^{\mu} \partial_{\mu} - m ) \psi = 0
```

(a) Show that one can construct a current $`j^{\mu}`$ which is conserved,

```math
\partial_{\mu} j^{\mu} = 0
```

Note that taking the adjoint of the Dirac equation gives

```math
0 = \psi^{\dagger} ( ( \gamma^{\mu} )^{\dagger} ( - \overleftarrow{\partial}_{\mu} ) - m ) = \psi^{\dagger} ( \overleftarrow{\partial}_{\mu} \gamma^{0} \gamma^{0} ( \gamma^{\mu} )^{\dagger} ) - m\gamma^{0} ) = - \bar{\psi} ( \overleftarrow{\partial}_{\mu} \gamma^{\mu} + m ) \gamma^{0}
```

In the first equality we use that the derivative $`\partial_{\mu} = - ip_{\mu}`$ is anti-Hermitian, since the momentum is Hermitian. In the second equality we use $`( \gamma^{0} )^{2} = - 1`$. In the third equality we use $`( \gamma )^{\mu} = \gamma^{0} \gamma^{\mu} \gamma^{0}`$. Therefore $`\bar{\psi} ( \overleftarrow{\partial}_{\mu} \gamma^{\mu} + m ) = 0`$.

Now consider the object $`j^{\mu} : = \bar{\psi} \gamma^{\mu} \psi`$, where $`\bar{\psi} : = \psi^{\dagger} \gamma^{0}`$. We compute

```math
\partial_{\mu} j^{\mu} = \bar{\psi} ( \overleftarrow{\partial}_{\mu} \gamma^{\mu} ) \psi + \bar{\psi} ( \gamma^{\mu} \overrightarrow{\partial}_{\mu} ) \psi = - m \bar{\psi} \psi + m \bar{\psi} \psi = 0
```

(b) Show that the $`j^{\mu}`$ you constructed is real.

We take the conjugate:

```math
( j^{\mu} )^{*} = ( \bar{\psi} \gamma^{\mu} \psi )^{*} = \psi^{\dagger} ( \gamma^{\mu} )^{\dagger} ( \gamma^{0} )^{\dagger} \psi = \psi^{\dagger} ( - ( \gamma^{0} )^{2} ) ( \gamma^{\mu} )^{\dagger} ( - \gamma^{0} ) \psi = \bar{\psi} \gamma^{0} ( \gamma^{\mu} )^{\dagger} \gamma^{0} \psi = \bar{\psi} \gamma^{\mu} \psi = j^{\mu}
```

Hence our current is real. In the 3rd equality we used that $`( \gamma^{0} )^{\dagger} = \gamma^{0} \gamma^{0} \gamma^{0} = - \gamma^{0}`$.

(c) Show that by choosing the overall sign of $`j^{\mu}`$, the zeroth component of $`j^{\mu}`$

```math
\rho : = j^{0}
```

can be made to be postive definite.

We compute

```math
\rho = j^{0} = \bar{\psi} \gamma^{0} \psi = \psi^{\dagger} \gamma^{0} \gamma^{0} \psi = - \psi^{\dagger} \psi
```

This is negative definite. Thus by defining $`j^{\mu} : = - \bar{\psi} \gamma^{\mu} \psi`$, we have $`\rho = j^{0} = \psi^{\dagger} \psi`$ positive definite.


---

[← Problem Set 7](51-problem-set-7.md) · [Contents](00-contents.md) · [Problem Set 8 →](53-problem-set-8.md)
