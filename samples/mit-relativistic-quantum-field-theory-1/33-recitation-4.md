[← Recitation 3](32-recitation-3.md) · [Contents](00-contents.md) · [Recitation 5 →](34-recitation-5.md)

---

# Recitation 4

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_rec04.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-recitation-4-5"></a>Recitation 4-5

**Wentao Cui**

**March 10, 2023**

</div>

<a id="01-the-path-integral-in-quantum-mechanics"></a>

## 1 The Path-Integral in Quantum Mechanics

### <a id="s-1-1-introduction-and-interpretation"></a>1.1 Introduction and Interpretation

Before talking about QFT, we’ll discuss the path-integral in QM, which is no more than a $`d = 0 + 1`$ dimensional QFT. The path-integral formulation of quantum mechanics generalizes the principle of least action. It takes in an action $`S`$ from a classical theory, and it gives you a quantum theory. This idea is known as path-integral quantization, and alongside canonical quantization it’s one of the ways we can bridge the classical and quantum worlds. By and far, I think the path-integral is the most intuitive.

The path-integral can be broken down into 2 fundamental parts.

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>The sole ingredient we feed the path-integral is an action. This is a functional, meaning for each function it returns a number, $`S`$ : $`x ( t ) \to \mathbb{R}`$. Now consider the object $`e^{iS [ x ( t ) ] / \hbar}`$. This is another functional which maps each path to a (now complex) number. The path-integral formulation tells us this is actually a _probability density_, which associates to each path a _weight_.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>With this probability density, we can compute probabilities. Here one has the formula

```math
\langle x_{b} ,t_{b} | A | x_{a} ,t_{a} \rangle = \int_{x ( t_{a} ) = x_{a}}^{x ( t_{b} ) = x_{b}} D [ x ( t ) ] Ae^{iS/ \hbar} , \quad S = \int_{t_{a}}^{t_{b}} d\tau L ( q, \dot{q} )
```

In particular we can take $`A = 𝟙`$ to recover what we call the path-integral.

```math
Z : = \langle x_{b} ,t_{b} | x_{a} ,t_{a} \rangle = \int_{x ( t_{a} ) = x_{a}}^{x ( t_{b} ) = x_{b}} D [ x ( t ) ] e^{iS/ \hbar}
```

That is, to calculate the probability of starting with an initial state at $`t_{a}`$ and ending up in some fnal state at $`t_{b}`$, we have to sum every single possible path from $`x_{a}`$ to $`x_{b}`$, weighted by our density. One may say that the particle takes ‘every path’, and the weights of diferent paths difer by a phase. Note that ‘all possible paths’ includes paths which are not continuous, or those where the particle travels faster than light. This may be eyebrow raising, but is in principle fne–no observables violate causality.

</div>

I’d like to emphasize that the crux of the physics lies in point 1, interpreting the object $`e^{iS/ \hbar}`$ as a probability weight. Once you have this, point 2 and everything else is just math, applying the tools of probability theory to do calculations.

You’ve all seen this idea before, namely in statistical mechanics. In the canonical ensemble one has the Boltzmann weight $`e^{- \beta \mathcal{H}}`$, and the partition function is akin to the path integral. Again, we have is a probability density associating to each confguration of your system a weight. Both quantum mechanics/feld theory and statistical mechanics/feld theory are probabilistic approaches towards doing physics, and the very same tools are used in both. Nevertheless, there are 2 major diferences.

<div align="right"><a href="pdf/mit8_323_s23_rec04.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_rec04.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Statistical mechanics takes a deterministic (classical) theory, and uses probabilities to simplify the system so we can compute things. In quantum mechanics probabilities are inherently fundamental to the system.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>In statistical mechanics, the Boltzmann factor is well-damped for confgurations with large energies, and the partition function is convergent. In quantum mechanics the $`- 1`$ is replaced by an $`i`$, which means instead of damping we have phases. The contribution of each path has the same magnitude, meaning the only way to enhance or suppress a confgurations are through superposition of phases: constructive and destructive interference.

Having no exponential suppression is problematic due to convergence issues. However, we may fx this via analytic continuation, by adding a small negative real part to the exponential:

```math
Z = \int D [ x ( t ) ] \exp ( ( 1 + i\epsilon ) iS/ \hbar )
```

This is akin to the Boltzmann weight in statistical physics. It is by no coincidence that I called this $`i\epsilon`$: it is the same as the $`i\epsilon`$ in the Feynman Green’s function, and this is how it manifests in the path-integral formalism.

</div>

### <a id="s-1-2-the-classical-limit"></a>1.2 The Classical Limit

We know that quantum mechanics in the limit of $`\hbar \to 0`$ gives us classical mechanics. Let us see how this happens in the path-integral formalism, where we expect to recover the principle of least action. This will give us intuition of what it means for a system to be ‘quantum’, as just how ‘quantum’ it can be. Our starting point is

```math
Z = \int D [ x ( t ) ] e^{iS/ \hbar}
```

As $`\hbar \to 0`$, the argument of the exponential blows up. The integrand becomes highly oscillatory with respect to the choice of path (the integration variable), and one expects no contribution from most points of the region of integration, where destructive interference is generic. However, there are stationary points where we can have non-trivial contributions.

To see this very explicitly, we consider a toy model that is much simpler. Here the ‘path-integral’ is a single integral, and we still have an $`\hbar`$ factor we can toggle.

```math
z = \int_{\mathbb{R}} dxe^{if ( x ) / \hbar}
```

For instance, we can have $`f ( x ) = ( x - 2 )^{2}`$, and consider the integrand as $`\hbar \to 0`$. [DRAW THIS] In a general small region $`x \in [ a, a + \delta ] , f`$ will oscillate rapidly, and the integral over the region will vanish. The exception is if $`f`$ doesn’t change much near a point, i.e. $`f^{\prime} ( x_{0} ) = 0`$. This is called a stationary point, and in this case all contributions of points near $`x_{0}`$ will interfere constructively. Because $`f`$ is almost constant at $`x_{0}`$, there is enough space for $`e^{if/ \hbar}`$ to contribute before the destructive interference washes it out. We can make this explicit by Taylor expanding near $`x_{0}`$, using that the linear term vanishes:

```math
f ( x ) = f ( x_{0} ) + \frac{1}{2} ( x - x_{0} )^{2} f^{\prime \prime} ( x_{0} ) + \cdots
```

```math
z = \int dx \exp \left( \frac{i}{\hbar} ( f ( x_{0} ) + \frac{1}{2} ( x - x_{0} )^{2} + \cdots ) \right)
```

```math
= e^{if ( x_{0} ) / \hbar} \int dx \exp \left( \frac{i}{2 \hbar} ( x - x_{0} )^{2} f^{\prime \prime} ( x_{0} ) \right) \left( 1 + \frac{i}{\hbar} \frac{1}{3 !} ( x - x_{0} )^{3} f^{\prime \prime \prime} ( x_{0} ) + \cdots \right)
```

```math
= e^{if ( x_{0} ) / \hbar} \sqrt{\frac{2 \pi i \hbar}{f^{\prime \prime} ( x_{0} )}} ( 1 + \text{ higher } \text{ order } )
```

<div align="right"><a href="pdf/mit8_323_s23_rec04.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_rec04.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

This is non-zero, and scales inversely with the second derivative at $`x_{0}`$, which measures how quickly $`f^{\prime} ( x )`$ stops being zero and destructive interference kicks in. In the last step we have performed a Gaussian integral and neglected higher-order terms. This is precisely a saddle-point approximation you might have used in statistical mechanics. If there is more than 1 extremum of the action (can be a minima, maxima, or saddle), one must sum over all these contributions to obtain the path-integral.

In the path-integral where we integrate over paths (infnitely many degrees of freedom), this works the same way. But instead of extremizing $`f`$, we are extremizing the action $`S`$. In the limit as $`\hbar \to 0`$ we only pick up contributions from paths $`x_{c} ( t )`$ where the functional derivative vanishes,

<!-- pdf2md:fix \frac{\delta S}{\delta x ( t )}_{x_{c}} = 0 -->

```math
\left. \frac{\delta S}{\delta x ( t )} \right|_{x_{c}} = 0
```
<!-- mdBun:improved by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The PDF prints no bar of “taken at” before the small condition here; it is put in (this improves on the PDF).

Much more on functional derivatives later. This equation says that taking the classical limit, the only contributing paths are those which don’t vary the action at frst order. This statement is precisely the principle of least action.

With this in mind, we can now interpret $`\hbar`$. When $`\hbar`$ is small but non-zero, the dominant trajectories are still those extremizing $`S`$, but now we have non-negligible contributions from generic paths. Our perfectly deterministic principle of least action has now been smeared by quantum fuctuations, giving rise to a probabilistic picture. In the opposite limit where $`\hbar \to \infty`$ the exponential is just 1 for every path: every path interferes constructively with every other, and quantum fuctuations wash out all classical order. A very general way to think about quantum efects are the fuctuations which smear the determinism of classical mechanics, made necessary by all paths contributing to the path-integral. The strength of these fuctuations is controlled by $`\hbar`$, a constant intrinsic to the theory. This is exactly like in statistical mechanics, where the analogous object to $`\hbar`$ is $`k_{B} T`$. At $`T = 0`$ your system is in a state which minimizes the energy with probability 1. Finite temperatures induce thermal fuctuations which smear out this order, and as $`T \to \infty`$ each microstate has the same contribution to the partition funcition: thermal fuctuations wash out all order, and your system has maximal entropy.

<a id="02-gaussian-integrals"></a>

## 2 Gaussian Integrals

In the above, we have used a saddle point approximation to explicitly compute a ‘path-integral’ with a single variable of integration. Of critical importance was the Gaussian integrand, which allowed us to perform the integral in the frst place. Generically in quantum mechanics and QFT, the path-integrals of all free theories can be reduced to computing an infnite number of Gaussian integrals. Even when we include interactions, we Taylor expand the theory around a free theory, which gives us again Gaussian integrals everywhere. Both here and in SFT the role of the Gaussian integral cannot be overemphasized (see: [https://en.wikipedia.org/wiki/Common](https://en.wikipedia.org/wiki/Common) integrals in quantum field theory), so in preparation we build up the tools for computing them in fnite dimensions. In fact, you can think of fnite dimensional Gaussian integrals as free 0 + 0-dimensional QFTs. These are often called matrix models.

### <a id="s-2-1-gaussian-integrals-in-1-dimension"></a>2.1 Gaussian Integrals in 1 Dimension

The Gaussian distribution in 1 dimension is given by the probability density

```math
p ( \phi \in \mathbb{R} ) = \sqrt{\frac{a}{2 \pi}} e^{- a\phi^{2} / 2}
```

The $`n`$th moment is

```math
\langle \phi^{n} \rangle = \frac{\int d\phi \phi^{n} e^{- a\phi^{2} / 2}}{Z ( a )} , \quad Z ( a ) : = \int dxe^{- a\phi^{2} / 2} = \sqrt{\frac{2 \pi}{a}}
```

<div align="right"><a href="pdf/mit8_323_s23_rec04.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_rec04.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

One can think of $`Z`$ as a primitive partition function or path-integral, but all it does now is act as a normalization. In QFT, these moments will correspond to correlation functions. Odd moments vanish because the integral is odd. We can compute even moments by diferentiating the normalization integral with respect to $`a`$:

```math
\langle \phi^{2 n} \rangle = \frac{1}{I ( a )} \frac{\partial^{n}}{\partial ( - \tfrac{a}{2} )^{n}} I ( a ) = \frac{( - 2 )^{n}}{I ( a )} \frac{\partial^{n}}{\partial a^{n}} \int d\phi e^{- a\phi^{2} / 2} = \frac{( 2 n - 1 ) ! !}{a^{n}}
```

Alternatively we can make use of the generating functional approach, which generalizes nicely to higher (and infnite) dimensions. We introduce the generating functional

<!-- pdf2md:fix Z ( J ) = \int d\phi e^{- a\phi^{2} / 2 + J\phi} = \sqrt{\frac{2 \pi}{a}} e^{J^{2} / 2 a} , \quad \langle x^{n} \rangle = \frac{1}{Z ( 0 )} \frac{\partial^{n}}{\partial J^{n}}_{J = 0} Z ( J ) -->

```math
Z ( J ) = \int d\phi e^{- a\phi^{2} / 2 + J\phi} = \sqrt{\frac{2 \pi}{a}} e^{J^{2} / 2 a} , \quad \langle x^{n} \rangle = \frac{1}{Z ( 0 )} \frac{\partial^{n}}{\partial J^{n}} \Big|_{J = 0} Z ( J )
```
<!-- mdBun:improved by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The PDF prints no bar of “taken at” before the small condition here; it is put in (this improves on the PDF).

We can explicitly compute $`J`$ by completing the square (a very important tool when working with path-integrals). In the other equation, each $`J`$-derivative brings a power of $`x`$ down into the integrand: taking $`n`$ derivatives and setting $`J = 0`$, we recover the $`n`$-th moment.

Now we compute the $`2 n`$th moment using the expression for $`J`$. The frst $`J`$-derivative of $`Z`$ brings down a power of $`J/a`$. Since we set $`J = 0`$ at the end of the computation, one of the remaining $`2 n - 1`$ derivatives must hit the factor of $`J`$. This gives the recursion relation

```math
\langle \phi^{2 n} \rangle = \frac{2 n - 1}{a} \langle \phi^{2 ( n - 1 )} \rangle \quad \Rightarrow \quad \langle \phi^{n} \rangle = \frac{( n - 1 ) ! !}{a}
```

### <a id="s-2-2-gaussian-integrals-in-n-dimensions"></a>2.2 Gaussian Integrals in $`n`$ Dimensions

The Gaussian distribution in $`n`$ dimensions is given by the probability density

```math
p ( \phi_{i} \in \mathbb{R}^{n} ) = \left( \frac{\det A}{2 \pi} \right)^{n/ 2} e^{- \tfrac{1}{2} \phi_{i} A_{ij} \phi_{j}} , \quad A^{\intercal} = A
```

For instance, if $`A = a 𝟙`$ we have $`p ( \phi ) = \left( \tfrac{a}{2 \pi} \right)^{n/ 2} e^{- \tfrac{1}{2} \phi_{i} \phi_{i}}`$. To compute moments we defne the generating functional

<!-- pdf2md:fix Z ( J ) = \int d^{n} \phi e^{- \tfrac{1}{2} \phi_{i} A_{ij} \phi_{j} + J_{i} \phi_{i}} , \quad \langle \phi_{i_{1}} \cdots \phi_{i_{k}} \rangle = \frac{1}{Z ( 0 )} \frac{\partial}{\partial J_{i_{1}}} \cdots \frac{\partial}{\partial J_{i_{k}}}_{J = 0} Z ( J ) -->

```math
Z ( J ) = \int d^{n} \phi e^{- \tfrac{1}{2} \phi_{i} A_{ij} \phi_{j} + J_{i} \phi_{i}} , \quad \langle \phi_{i_{1}} \cdots \phi_{i_{k}} \rangle = \frac{1}{Z ( 0 )} \frac{\partial}{\partial J_{i_{1}}} \cdots \frac{\partial}{\partial J_{i_{k}}} \Big|_{J = 0} Z ( J )
```
<!-- mdBun:improved by="Claude" -->

> [!NOTE]
> **Edited by Claude.** The PDF prints no bar of “taken at” before the small condition here; it is put in (this improves on the PDF).

We can compute the generating functional by completing the square for matrices:

```math
- \frac{1}{2} \phi_{i} A_{ij} \phi_{j} + J_{i} \phi_{i} = - \frac{1}{2} ( \phi_{i} A_{ij} \phi_{j} - 2 J_{i} \phi_{i} ) = ( \phi - A^{- 1} J )_{i} A_{ij} ( \phi - A^{- 1} J )_{j} - J_{i} A_{ij}^{- 1} J_{j}
```

```math
Z ( J ) = \int d^{n} \phi \exp \left( - \frac{1}{2} \left( \phi_{i} A_{ij} \phi_{j} - J_{i} A_{ij}^{- 1} J_{j} \right) \right) = \frac{( 2 \pi )^{n}}{\det A} e^{\tfrac{1}{2} J_{i} A_{ij}^{- 1} J_{j}}
```

This is a useful trick. Now we can proceed as the 1D case to calculate correlators. The frst derivative $`\frac{\partial}{\partial J_{{}^{i} k}}`$ brings down $`A_{i_{k} j} J_{j}`$, using that $`A`$ is symmetric. One of the remaining derivatives must eliminate the $`J_{j}`$ term. Summing over all possibilities one has

```math
\langle \phi_{i_{1}} \cdots \phi_{i_{k}} \rangle = \sum_{\text{ Wick }} \langle \phi_{a} \phi_{b} \rangle \cdots \langle \phi_{c} \phi_{d} \rangle = \sum_{\text{ Wick }} A_{ab}^{- 1} \cdots A_{cd}^{- 1}
```

The sum is over Wick constractions of the indices $`\{ i_{1} ,\dots ,i_{k} \}`$. This is the set of all pairs we can form out of the indices. A pair is often denoted by a connector, for instance:

```math
\langle \phi_{1} \phi_{2} \phi_{3} \phi_{4} \rangle = \langle \phi_{1} \phi_{2} \phi_{3} \phi_{4} \rangle + \langle \phi_{1} \phi_{2} \phi_{3} \phi_{4} \rangle + \langle \phi_{1} \phi_{2} \phi_{3} \phi_{4} \rangle = A_{1 2}^{- 1} A_{3 4}^{- 1} + A_{1 3}^{- 1} A_{2 4}^{- 1} + A_{1 4}^{- 1} A_{2 3}^{- 1}
```

For instance, if our Gaussian has $`A = a 𝟙`$, i.e. $`p ( x ) \propto e^{- \tfrac{1}{2} x_{i} x_{i}}`$, then

```math
\langle \phi_{1} \phi_{2} \phi_{3} \phi_{4} \rangle = a ( \delta_{1 2} \delta_{3 4} + \delta_{1 3} \delta_{2 4} + \delta_{1 4} \delta_{2 3} )
```


---

[← Recitation 3](32-recitation-3.md) · [Contents](00-contents.md) · [Recitation 5 →](34-recitation-5.md)
