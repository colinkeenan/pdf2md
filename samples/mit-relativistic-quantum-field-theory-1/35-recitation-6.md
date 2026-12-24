[← Recitation 5](34-recitation-5.md) · [Contents](00-contents.md) · [Recitation 7 →](36-recitation-7.md)

---

# Recitation 6

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_rec06.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-recitation-6"></a>Recitation 6

**Wentao Cui**

**March 24, 2023**

</div>

## <a id="s-1-combinatorics"></a>1 Combinatorics

We consider the 3-point interaction $`\mathcal{L}_{I} = \tfrac{\lambda}{3 !} \phi^{3}`$, and compute to second order in $`\lambda`$ the object:

```math
G_{2} = \langle \Omega | T \phi ( x_{1} ) \phi ( x_{2} ) | \Omega \rangle = \frac{\langle 0 | T \phi ( x_{1} ) \phi ( x_{2} ) e^{\tfrac{i\lambda}{3 !} \int d^{4} z\phi^{3} ( z )} | 0 \rangle}{\langle 0 | T e^{\tfrac{i\lambda}{3 !} \int d^{4} z\phi^{3} ( z )} | 0 \rangle} = \frac{N}{D}
```

We will compute this object using 3 diferent approaches to simplify the combinatorics, each simpler and more useful than the last.

<a id="01-1-1-wick-contractions"></a>

## 1.1 Wick Contractions

We start with the denominator.

```math
\langle 0 | T e^{\tfrac{i\lambda}{3 !} \int d^{4} z\phi^{3} ( z )} | 0 \rangle = \sum_{s = 0}^{2} \frac{( i\lambda / 3 ! )^{s}}{s !} \int d^{4} z_{1} \cdots d^{4} z_{s} \langle 0 | \phi^{3} ( z_{1} ) \cdots \phi^{3} ( z_{s} ) | 0 \rangle + \mathcal{O} ( \lambda^{3} )
```

```math
= 1 + i\lambda \int d^{4} z \langle 0 | \phi^{3} ( z ) | 0 \rangle - \frac{\lambda^{2}}{2 ( 3 ! )^{2}} \int d^{4} z_{1} d^{4} z_{2} \langle 0 | \phi^{3} ( z_{1} ) \phi^{3} ( z_{2} ) | 0 \rangle
```

The order $`\lambda^{1}`$ term vanishes, since it is a correlator of an odd number of felds, so there are no ways to Wick-pair them. It remains to evaluate the object $`\langle 0 | \phi ( z_{1} ) \phi ( z_{1} ) \phi ( z_{1} ) \phi ( z_{2} ) \phi ( z_{2} ) \phi ( z_{2} ) | 0 \rangle`$. There are two

![Figure 1 (p. 1)](images/mit8_323_s23_rec06-fig-p001-1.svg)

_Figure 1 (p. 1)_

Putting everything together, we have

```math
D = 1 - \lambda^{2} \int d^{4} z_{1} d^{4} z_{2} \left[ \frac{1}{8} G_{F} ( 0 , 0 )^{2} G_{F} ( z_{1} ,z_{2} ) + \frac{1}{1 2} G_{F} ( z_{1} ,z_{2} )^{3} \right] + \mathcal{O} ( \lambda^{3} )
```

```math
\frac{1}{D} = 1 + \lambda^{2} \int d^{4} z_{1} d^{4} z_{2} \left[ \frac{1}{8} G_{F} ( 0 , 0 )^{2} G_{F} ( z_{1} ,z_{2} ) + \frac{1}{1 2} G_{F} ( z_{1} ,z_{2} )^{3} \right] + \mathcal{O} ( \lambda^{3} )
```

<div align="right"><a href="pdf/mit8_323_s23_rec06.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_rec06.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a> <sup>Now the numerator.</sup>

```math
\langle 0 | T \phi ( x_{1} ) \phi ( x_{2} ) e^{\tfrac{i\lambda}{3 !} \int d^{4} z\phi^{3} ( z )} | 0 \rangle = \sum_{s = 0}^{2} \frac{( i\lambda / 3 ! )^{s}}{s !} \int d^{4} z_{1} \cdots d^{4} z_{s} \langle 0 | \phi ( x_{1} ) \phi ( x_{2} ) \phi^{3} ( z_{1} ) \cdots \phi^{3} ( z_{s} ) | 0 \rangle + \mathcal{O} ( \lambda^{3} )
```

```math
\begin{aligned} &= \langle 0 | \phi ( x_{1} ) \phi ( x_{2} ) | 0 \rangle + i\lambda \int d^{4} z \langle 0 | \phi ( x_{1} ) \phi ( x_{2} ) \phi^{3} ( z ) | 0 \rangle \\ & \quad - \frac{\lambda^{2}}{2 ( 3 ! )^{2}} \int d^{4} z_{1} d^{4} z_{2} \langle 0 | \phi ( x_{1} ) \phi ( x_{2} ) \phi^{3} ( z_{1} ) \phi^{3} ( z_{2} ) | 0 \rangle \end{aligned}
```

The frst term is the result from the free theory, in the absence of interactions. The linear term in $`\lambda`$ is again odd in $`\phi`$’s, so vanishes. We need to compute the quadratic term. There are several ways of Wick contracting, given below.

Contraction Type # Ways Value (per contraction) Diagram Notes

<!-- pdf2md:fix \langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 2 \times 3 \quad G_{x_{1} ,z_{1}}^{F} G_{x_{2} ,z_{1}}^{F} G_{z_{1} ,z_{2}}^{F} G_{z_{2} ,z_{2}}^{F} \quad ⊢⃝ -->

```math
\langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 2 \times 3 \quad G_{x_{1} ,z_{1}}^{F} G_{x_{2} ,z_{1}}^{F} G_{z_{1} ,z_{2}}^{F} G_{z_{2} ,z_{2}}^{F} \quad ⊢⃝
```

> [!NOTE]
> **Edited by Claude.** This row and the seven after it are the rows of a table on the page (contraction type, number of ways, value per contraction, diagram, notes). Left as built: the letters and factors are right. The brackets the page draws over the fields to show which are contracted are not shown here, and the small diagrams are only hinted at by their signs: see the page in the PDF.

<!-- pdf2md:fix \langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 2 \times 3 \quad G_{x_{1} ,z_{2}}^{F} G_{x_{2} ,z_{2}}^{F} G_{z_{1} ,z_{1}}^{F} G_{z_{1} ,z_{2}}^{F} \quad ⊢⃝ \quad \text{ above } \text{ with } z_{1} \leftrightarrow z_{2} -->

```math
\langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 2 \times 3 \quad G_{x_{1} ,z_{2}}^{F} G_{x_{2} ,z_{2}}^{F} G_{z_{1} ,z_{1}}^{F} G_{z_{1} ,z_{2}}^{F} \quad ⊢⃝ \quad \text{ above } \text{ with } z_{1} \leftrightarrow z_{2}
```

<!-- pdf2md:fix \langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 3 \quad G_{x_{1} ,z_{1}}^{F} G_{x_{2} ,z_{2}}^{F} G_{z_{1} ,z_{1}}^{F} G_{z_{2} ,z_{2}}^{F} \quad -⃝ ⃝- -->

```math
\langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 3 \quad G_{x_{1} ,z_{1}}^{F} G_{x_{2} ,z_{2}}^{F} G_{z_{1} ,z_{1}}^{F} G_{z_{2} ,z_{2}}^{F} \quad -⃝ ⃝-
```

<!-- pdf2md:fix \langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 3 \quad G_{x_{1} ,z_{2}}^{F} G_{x_{2} ,z_{1}}^{F} G_{z_{1} ,z_{1}}^{F} G_{z_{2} ,z_{2}}^{F} \quad -⃝ ⃝- \quad \text{ above } \text{ with } z_{1} \leftrightarrow z_{2} -->

```math
\langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 3 \quad G_{x_{1} ,z_{2}}^{F} G_{x_{2} ,z_{1}}^{F} G_{z_{1} ,z_{1}}^{F} G_{z_{2} ,z_{2}}^{F} \quad -⃝ ⃝- \quad \text{ above } \text{ with } z_{1} \leftrightarrow z_{2}
```

<!-- pdf2md:fix \langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 3 \times 2 \quad G_{x_{1} ,z_{1}}^{F} G_{x_{2} ,z_{2}}^{F} G_{z_{1} ,z_{2}}^{F} G_{z_{1} ,z_{2}}^{F} \quad -⃝- -->

```math
\langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 3 \times 2 \quad G_{x_{1} ,z_{1}}^{F} G_{x_{2} ,z_{2}}^{F} G_{z_{1} ,z_{2}}^{F} G_{z_{1} ,z_{2}}^{F} \quad -⃝-
```

<!-- pdf2md:fix \langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 3 \times 2 \quad G_{x_{1} ,z_{2}}^{F} G_{x_{2} ,z_{1}}^{F} G_{z_{1} ,z_{2}}^{F} G_{z_{1} ,z_{2}}^{F} \quad -⃝- \quad \text{ above } \text{ with } z_{1} \leftrightarrow z_{2} -->

```math
\langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 3 \times 2 \quad G_{x_{1} ,z_{2}}^{F} G_{x_{2} ,z_{1}}^{F} G_{z_{1} ,z_{2}}^{F} G_{z_{1} ,z_{2}}^{F} \quad -⃝- \quad \text{ above } \text{ with } z_{1} \leftrightarrow z_{2}
```

```math
\langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle \quad 3 \times 3 \quad G_{x_{1} ,x_{2}}^{F} G_{z_{1} ,z_{1}}^{F} G_{z_{1} ,z_{2}}^{F} G_{z_{2} ,z_{2}}^{F} \quad -- \quad ⃝- -⃝ \quad \text{ vacuum }
```

$`\langle \phi_{x_{1}} \phi_{x_{2}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{1}} \phi_{z_{2}} \phi_{z_{2}} \phi_{z_{2}} \rangle`$ 3 $`{}_{\times 2 \quad G_{x_{1} ,x_{2}}^{F} G_{z_{1} ,z_{2}}^{F} G_{z_{1} ,z_{2}}^{F} G_{z_{1} ,z_{2}}^{F} \quad --} \in \ni`$ vacuum

Putting everything together, we have

```math
\frac{N}{D} = \frac{G_{F} ( x_{1} ,x_{2} ) ( 1 + \text{ vac } . ) + N_{\text{ no } \text{ vac } .}}{1 + \text{ vac } .} + \mathcal{O} ( \lambda^{3} ) = G_{F} ( x_{1} ,x_{2} ) + N_{\text{ no } \text{ vac } .} + \mathcal{O} ( \lambda^{3} )
```

```math
= G_{F} ( x_{1} ,x_{2} ) - \frac{\lambda^{2}}{2} \int d^{4} z_{1} d^{4} z_{2} [ G_{x_{1} ,z_{1}} G_{x_{2} ,z_{1}} G_{z_{1} ,z_{2}} G_{0 , 0} + \frac{1}{2} G_{x_{1} ,z_{1}} G_{x_{2} ,z_{2}} G_{0 , 0}^{2} +
```

```math
+ G_{x_{1} ,z_{1}} G_{x_{2} ,z_{2}} G_{z_{1} ,z_{2}} G_{z_{1} ,z_{2}} ]
```

<div align="right"><a href="pdf/mit8_323_s23_rec06.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_rec06.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a> <sup>1.2 Feynman Rules in Position Space</sup>

The Feynman rules give a prescription to evaluate the Gell-Mann Low formula, which takes less thinking than Wick contractions, although the combinatorics (read: symmetry factors) can be more confusing. The idea is to write down a set of diagrams corresponding to the terms in the Taylor expansion of $`e^{iS_{I}}`$. We can compute each diagram using the Feynman rules, and adding a combinatorial factor.

The procedure is as follows.

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Draw the external and internal vertices to desired order in perturbation theory.

- An external vertex has 1 leg, and correspond to the position (or momenta) of felds in the correlator. For a given correlator, the number of external vertices is always the same.

- An internal vertex corresponding to $`S_{I} = \lambda \phi^{k} /k !`$ has $`k`$ legs. Each external vertex corresponds to a position (or momentum) $`z`$ which is integrated over, coming from a power of $`S_{I} = \int d^{d} z ( \cdots )`$ when Taylor expanded. To compute up to $`\lambda^{r}`$ in perturbation theory, one must consider all diagrams with $`\leq r`$ internal vertices.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>Connect the vertices using the legs in all (topologically distinct) ways to get all of the diagrams. Drop diagrams which have vacuum bubbles (i.e. a disconnected component with no external legs attached). These are cancelled out by the denominator in the Gell-Mann Low formula (see: your problem set.)

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>Feynman rules. For each diagram, write its contribution using the following ‘Feynman rules’.

- Each external vertex contributes as 1. Sometimes you may see this written with a factor $`e^{- ix \cdot p}`$: this is just a Fourier factor to convert to momentum space.

- Each internal vertex corresponding to a term $`i\lambda \phi^{k} /k ! \subset iS_{I}`$ contributes as $`i\lambda`$.

- Each edge between vertices corresponds to a Wick contraction between the felds at those points, hence contributes $`G_{F} ( x - y )`$.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">4. </span>Symmetry factors. This is the most confusing step.

Note that the Feynman rules in (3) don’t include any $`k !`$ or $`r !`$ (perturbation order) combinatorial factors. This is because we have assumed naı̈ve combinatorics, amounting to 2 statements:

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(a) </span>There are $`k !`$ ways to permute the legs of each vertex, each of which prescribe a way to ‘connect’ the vertex to the rest of the diagram via Wick contractions. If each permutation leads to a distinct contraction, we pick up a $`k !`$ factor which cancels out with the $`1 /k !`$ factor in associated to the vertex in $`S_{I}`$. Hence, we can ignore both.

</div>

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(b) </span>Working to order $`r`$ in perturbation theory, there are $`r !`$ ways to permute the diferent internal vertices. If each permutation leads to a distinct set of contractions, we pick up an $`r !`$ factor which cancels out with the $`1 /r !`$ in the Taylor expansion of the exponential. Hence, we can ignore both.

</div>

<a id="corrected-combinatorics"></a>Corrected combinatorics: there are certain situations where this naı̈ve counting breaks down. In particular, some permutation of vertex legs or internal vertices lead to the same Wick contraction, so the naı̈ve prescription is overcounting. To correct this we divide by a ‘symmetry factor’, which should be assigned (multiplicatively) in the following cases:

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(a) </span>Propagators starting and ending at the same point: $`\times \tfrac{1}{2}`$ Since these are Wick contracted, permuting them leads to the same Wick contraction.

<div align="right"><a href="pdf/mit8_323_s23_rec06.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_rec06.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(b) </span>$`j`$ propagators connecting 2 internal vertices: $`\times \tfrac{1}{j !}`$ Naı̈vely we pick up a factor of $`j !`$ from permuting these legs of each vertex, so $`j !`$<sup>2</sup> in total. However, there are only $`j !`$ ways to Wick contract, hence we overcount by $`j ! .`$

</div>

<div class="item" style="clear:both;padding-left:1.9em">

<span style="display:inline-block;white-space:nowrap;width:1.9em;margin-left:-1.9em">(c) </span>$`j`$ internal vertices which are interchangeable in how they connect to the diagram: $`\times \tfrac{1}{j !}`$

Permuting these vertices lead to identical Wick contractions, so we naı̈vely overcount by $`j !`$

</div>

</div>

Let us use these to compute the example from above. We have the following diagrams and their contri-

![Figure 2 (p. 4)](images/mit8_323_s23_rec06-fig-p004-1.svg)

_Figure 2 (p. 4)_

Together with the 0th order piece, we have our result from before, using the shorthand $`G_{x,y} : = G_{F} ( x, y )`$.

```math
G_{2} = G_{x_{1} ,x_{2}} - \frac{\lambda^{2}}{2} \int d^{4} z_{1} d^{4} z_{2} [ G_{x_{1} ,z_{1}} G_{x_{2} ,z_{1}} G_{z_{1} ,z_{2}} G_{0 , 0} + \frac{1}{2} G_{x_{1} ,z_{1}} G_{x_{2} ,z_{2}} G_{0 , 0}^{2} + G_{x_{1} ,z_{1}} G_{x_{2} ,z_{2}} G_{z_{1} ,z_{2}} G_{z_{1} ,z_{2}} ]
```

<a id="02-1-3-feynman-rules-in-momentum-space"></a>

## 1.3 Feynman Rules in Momentum Space

These are very similar to the Feynman rules in position space. However, the diagrams are simpler to evaluate because we can make use of momentum conservation and the explicit form of the propagator in momentum space to simplify our expression.

The procedure is as follows.

1. Draw the external and internal vertices to desired order in perturbation theory. (same)

2. Draw down all topologically distinct diagrams without vacuum bubbles. (same)

3. Feynman rules: these are now diferent.

- Each external vertex contributes as 1. Sometimes you may see this written with a factor $`e^{ix \cdot p}`$:

  this is just a Fourier factor to convert to position space.

- Each internal vertex contributes $`i\lambda \delta^{( 4 )} ( \sum p_{\text{ in }} - \sum p_{\text{ out }} )`$.

  **–** Note: we can see how this comes from taking the position space Feynman rules: we have a Fourier phase for each felds at an internal vertex point $`x`$, totalling to $`e^{- ix ( \sum iq_{i} )}`$. Integrating over the internal vertex location $`x`$ produces the desired $`\delta`$-function.

  We account for the $`\delta`$-function by imposing momentum conservation at each vertex. This fxes all internal momenta, aside from those running in a loop, which are still integrated over. This includes the total momentum conservation $`( 2 \pi )^{4} \delta^{( 4 )} ( \sum p_{\text{ in }} - \sum p_{\text{ out }} )`$

- Each edge (Wick contraction) contributes $`G_{F} ( p ) = \frac{- i}{p^{2} + m^{2} - i\epsilon}`$

4. Symmetry factors: these are the same as in position space. (same)<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_rec06.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p5" href="pdf/mit8_323_s23_rec06.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></span> Let us use these to compute the example from above. We have the following diagrams and their contri-

![Figure 3 (p. 5)](images/mit8_323_s23_rec06-fig-p005-1.svg)

_Figure 3 (p. 5)_

Summing the contributions, we get

```math
\begin{aligned} G_{2} ( p_{1} ,p_{2} ) &= - \frac{\lambda^{2}}{2} ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} - p_{2} ) \frac{1}{p_{1}^{2} + m^{2} - i\epsilon} \frac{1}{p_{2}^{2} + m^{2} - i\epsilon} \\ & \quad \left[ \int \tfrac{đ^{4} k}{( k^{2} + m^{2} - i\epsilon ) ( ( p - k )^{2} + m^{2} - i\epsilon )} + \tfrac{1}{( p_{1} - p_{2} )^{2} + m^{2} - i\epsilon} \int \tfrac{đ^{4} k}{k^{2} + m^{2} - i\epsilon} + \tfrac{1}{2} \left( \int \tfrac{đ^{4} k}{k^{2} + m^{2} - i\epsilon} \right)^{2} \right] \end{aligned}
```


---

[← Recitation 5](34-recitation-5.md) · [Contents](00-contents.md) · [Recitation 7 →](36-recitation-7.md)
