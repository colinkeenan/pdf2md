[← Problem Set 5 Solutions](48-problem-set-5-solutions.md) · [Contents](00-contents.md) · [Problem Set 6 Solutions →](50-problem-set-6-solutions.md)

---

# Problem Set 6

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-6"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset06.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 6

Mar. 14, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 4.1 – 4.6

- Peskin & Schroeder Chap. 9.1–9.2

<a id="notes"></a>**Notes:**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>We showed that for a quantum field theory of real scalar $`\phi , n`$-point time-ordered correlation functions can be expressed in terms of path integrals as

<a id="eq-1"></a>

```math
\begin{aligned} G_{n} ( x_{1} , \cdots ,x_{n} ) &= \langle \Omega | T ( \phi ( x_{1} ) \cdots \phi ( x_{n} ) ) | \Omega \rangle \\ &= \frac{\int D\phi e^{iS [ \phi ]} \phi ( x_{1} ) \cdots \phi ( x_{n} )}{\int D\phi e^{iS [ \phi ]}} \end{aligned} \qquad \text{(1)}
```

where the path integrals of both upstairs and downstairs are defined by integrating over all configurations of $`\phi ( t, \vec{x} )`$ satisfying

<a id="eq-2"></a>

```math
\lim_{t \to \pm \infty} \phi ( t, \vec{x} ) = 0 , \lim_{| \vec{x} |\to \infty} \phi ( t, \vec{x} ) = 0 . \qquad \text{(2)}
```

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>In perturbation theory, it is convenient to express $`G_{n}`$ in terms of free theory quantities as

<a id="eq-3"></a>

```math
G_{n} ( x_{1} , \cdots x_{n} ) = \frac{\left\langle 0 \middle| T\phi ( x_{1} ) \phi ( x_{2} ) \cdots \phi ( x_{n} ) e^{- i \int_{-\infty}^{\infty} H_{I} dt} \middle| 0 \right\rangle}{\left\langle 0 \middle| Te^{- i \int_{-\infty}^{\infty} H_{I} dt} \middle| 0 \right\rangle} \qquad \text{(3)}
```

Note that

<a id="eq-4"></a>

```math
\int d^{4} x \mathcal{L}_{I} = - \int dtH_{I} \qquad \text{(4)}
```

and we will use both these two forms.

<div align="right"><a href="pdf/mit8_323_s23_pset06.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset06.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>When we write expressions like

<a id="eq-5"></a>

<!-- pdf2md:fix \left\langle 0 \middle| T\phi ( x_{1} ) \phi ( x_{2} ) e^{- i \int_{-\infty}^{\infty} H_{I} dt} \middle| 0 \right\rangle_{\infty} \qquad \text{(5)} -->

```math
\left\langle 0 \middle| T\phi ( x_{1} ) \phi ( x_{2} ) e^{- i \int_{-\infty}^{\infty} H_{I} dt} \middle| 0 \right\rangle \qquad \text{(5)}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** An ∞ of the sentence below had come out at the end of this equation; it is back in that sentence, where each of the three exponentials is e^(−i∫H_I dt) with the limits −∞ and ∞.

the time ordering includes both $`\phi ( x_{1} ) \phi ( x_{2} )`$ and <span class="fix" data-was="&#36;&#96;e^{- i \int_{-\infty} H_{I} dt}&#96;&#36;. One might be puzzled by what we mean by time ordering of &#36;&#96;e^{- i} \frac{\int_{-\infty}^{\infty} H_{I} dt}{\infty}&#96;&#36; as there is a time integral in the exponential. One should understand &#36;&#96;e^{- i \int_{-\infty} H_{I} dt}&#96;&#36;" data-by="Claude">$`e^{- i \int_{-\infty}^{\infty} H_{I} dt}`$. One might be puzzled by what we mean by time ordering of $`e^{- i \int_{-\infty}^{\infty} H_{I} dt}`$ as there is a time integral in the exponential. One should understand $`e^{- i \int_{-\infty}^{\infty} H_{I} dt}`$</span> as a power series and then do time ordering inside the integrals. More explicitly,

<a id="eq-6"></a>

```math
Te^{- i \int_{-\infty}^{\infty} H_{I} dt} \equiv \sum_{n = 0}^{\infty} \frac{( - i )^{n}}{n !} \int_{-\infty}^{\infty} dt_{1} dt_{2} \cdots dt_{n} T ( H_{I} ( t_{1} ) H_{I} ( t_{2} ) \cdots H_{I} ( t_{n} ) ) . \qquad \text{(6)}
```

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>Peskin and Schroeder’s notion of connected diagrams, as discussed on p.97-p.98, is confusing and non-standard, as it includes diagrams with disconnected parts! To make things even more confusing, they use different notions of connected diagrams in Sec. 4.4 and Sec. 4.6. The definition of Sec. 4.6 (see p.114) is the same as that in lecture.

Below by **connected diagrams** we mean diagrams with no disconnected parts. For example, among diagrams in eq (4.58) on p.99 of Peskin and Schroeder, only the first diagram in the second line and the diagrams in the third line are connected.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">5. </span>Some of you may have observed that some expressions for correlation functions I wrote down in lectures are divergent. You will also find divergences in various expressions you will write down in this pset. As is the case for the energy density of the free scalar field theory we already encountered, such divergences are ubiquitous in quantum field theories and reflect that a QFT has an infinite number of _local_ degrees of freedom. We then have to understand two issues:

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>How to make sense of physical observables which are seemingly divergent.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Why we can do perturbation theory if the terms in perturbative series are divergent.

</div>

The first issue is addressed by the program of renormalization, which is a mathematical procedure for extracting unambiguous, finite answers out of apparently divergent expressions.

The renormalization program, developed in late 1940’s and early 1950’s, was hugely successful in getting sensible answers which compared well with experiments. It, however, does not address the second issue.

The second issue was only understood after the development of Wilson’s renormalization group program in late 1960’s and early 1970’s.

<div align="right"><a href="pdf/mit8_323_s23_pset06.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset06.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

Both these issues will be discussed in QFT2. In QFT1, we will only concern ourselves with the leading term in perturbative expansions of scattering amplitudes, which as we will see are not divergent.

</div>

<a id="problem-set-6"></a>**Problem Set 6**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**Particle production by an external source: continued (10 points)** Consider again Prob. 2 of Pset 4. Introduce

<a id="eq-7"></a>

```math
Z [ J ] = \int D\phi e^{i \int d^{4} x \mathcal{L}} , \quad Z_{0} = Z [ J = 0 ] = \int D\phi e^{i \int d^{4} x \mathcal{L}_{0}} \qquad \text{(7)}
```

where $`\mathcal{L}`$ is given by equation (17) of pset 4, which we copy here for your convenience

<a id="eq-8"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} + J ( x ) \phi = \mathcal{L}_{0} + J ( x ) \phi . \qquad \text{(8)}
```

Using similar tricks as we introduced in lecture to derive (1), you can show that

<a id="eq-9"></a>

```math
\langle 0 , + \infty | 0 , - \infty \rangle = \frac{Z [ J ]}{Z_{0}} \qquad \text{(9)}
```

with an appropriate $`i\epsilon`$ prescription. I will not ask you to derive the above equation, but you should think about yourself how it can be derived.

Using (9) to find the probability of no particle production

<a id="eq-10"></a>

```math
P_{0} = | \langle 0 , + \infty | 0 , - \infty \rangle |^{2} . \qquad \text{(10)}
```

by directly evaluating the path integrals (7). You should verify that it reproduces the answer you obtained in part 2(h) of pset 4.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Connected diagrams (30 points)**

Below the notion of connected diagrams follows that defined in item 4 of Notes at the beginning.

Consider the $`\lambda \phi^{4}`$ theory discussed in lecture, i.e.

<a id="eq-11"></a>

```math
H_{I} = \frac{\lambda}{4 !} \int d^{3} x\phi^{4} ( x ) . \qquad \text{(11)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset06.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset06.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>List all _connected_ diagrams for

<a id="eq-12"></a>

```math
\left\langle 0 | T\phi ( x_{1} ) \phi ( x_{2} ) e^{- i \int_{-\infty}^{\infty} H_{I} dt} | 0 \right\rangle \qquad \text{(12)}
```

to order <span class="fix" data-was="&#36;&#96;O ( \lambda^{2} )&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} ( \lambda^{2} )`$</span>, and give the symmetry factor for each diagram.

For diagrams at <span class="fix" data-was="&#36;&#96;O ( \lambda^{0} )&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} ( \lambda^{0} )`$</span> and <span class="fix" data-was="&#36;&#96;O ( \lambda )&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} ( \lambda )`$</span> orders write down their expressions in _both_ coordinate and momentum space.

At order <span class="fix" data-was="&#36;&#96;O ( \lambda^{2} )&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} ( \lambda^{2} )`$</span> choose one diagram to write down its coordinate and momentum space expressions.

You do not need to evaluate the integrals.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>List all _connected_ diagrams of the four-point function

<a id="eq-13"></a>

```math
G_{4} ( x_{1} ,x_{2} ,x_{3} ,x_{4} ) = \langle \Omega | T\phi ( x_{1} ) \phi ( x_{2} ) \phi ( x_{3} ) \phi ( x_{4} ) | \Omega \rangle \qquad \text{(13)}
```

to order <span class="fix" data-was="&#36;&#96;O ( \lambda^{2} )&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} ( \lambda^{2} )`$</span>, and choose _two of them_ to write down their respective expressions in _both_ coordinate and momentum space. You do not need to do the integrals.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**Vacuum diagrams (30 points)**<br>
For $`\lambda \phi^{4}`$ theory (11), consider the quantity

<a id="eq-14"></a>

```math
Z_{0} = \left\langle 0 \middle| Te^{- i \int_{-\infty}^{\infty} H_{I} dt} \middle| 0 \right\rangle \qquad \text{(14)}
```

where the expectation value is evaluated in the free theory. We also assume that the free theory vacuum $`| 0 \rangle`$ is properly normalized, i.e. $`\langle 0 | 0 \rangle = 1`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Consider

<a id="eq-15"></a>

```math
W_{0} = \log Z_{0} . \qquad \text{(15)}
```

Show that $`W_{0}`$ can be written in a form

<a id="eq-16"></a>

```math
W_{0} = C - i\varepsilon VT \qquad \text{(16)}
```

where $`C`$ is some constant independent of the spacetime volume, $`\varepsilon`$ is the energy density difference between the full and free theories, and $`VT`$ is the total _spacetime_ volume. Note $`T = t - t^{\prime}`$ where $`t \to \infty`$ and $`t^{\prime} \to -\infty`$ are respectively upper and lower limits of the path integrals.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>The Feynman diagrams in perturbative expansion of $`Z_{0}`$ have no external lines, which are often called vacuum diagrams or vacuum bubbles. We thus say that $`Z_{0}`$ is obtained by summing over vacuum diagrams. Show that $`W_{0}`$ is the sum of _connected_ vacuum diagrams.

Note that the statement in fact applies to all theories.

<a id="hint"></a>_Hint: consult discussion of Peskin and Schroeder on p.96-98._ The discussion of Peskin and Schroeder is not great, but hopefully you can get the key idea and write down your own proof.

<div align="right"><a href="pdf/mit8_323_s23_pset06.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset06.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Write down the expression for $`\varepsilon`$ to order <span class="fix" data-was="&#36;&#96;O ( \lambda^{2} )&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} ( \lambda^{2} )`$</span>. You can write it either in coordinate or momentum space. It is enough to write it formally as integrations of Feynman propagators. You do not need to evaluate the integrals.

<a id="note"></a>_Note: the expression is divergent!_

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**General** $`n`$**-point function (10 points)**<br>
Prove that in evaluating $`n`$-point function (3), diagrams that contain factor(s) of vacuum diagrams all cancel. That is, $`G_{n}`$ is obtained by summing all diagrams without any vacuum diagram factors. In lecture we saw a specific example of this cancellation when considering two-point function at order <span class="fix" data-was="&#36;&#96;O ( \lambda )&#96;&#36;" data-to="improve" data-by="Claude">$`\mathcal{O} ( \lambda )`$</span>. Here you will see that the cancellation is not an accident.

The statement is in fact is true for any $`H_{I}`$. But it is enough if you could prove it for the $`\lambda \phi^{4}`$ theory.

<a id="hint-2"></a>_Hint: Peskin and Schroeder gives a proof for the two-point function on p.96-98, which can be easily generalized to_ $`n`$_-point functions._ The discussion of Peskin and Schroeder is not great, but hopefully you can get the key idea and write down your own proof.

</div>


---

[← Problem Set 5 Solutions](48-problem-set-5-solutions.md) · [Contents](00-contents.md) · [Problem Set 6 Solutions →](50-problem-set-6-solutions.md)
