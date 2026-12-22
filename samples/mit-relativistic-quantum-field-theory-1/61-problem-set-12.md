[← Problem Set 11 Solutions](60-problem-set-11-solutions.md) · [Contents](00-contents.md) · [Problem Set 12 Solutions →](62-problem-set-12-solutions.md)

---

# Problem Set 12

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-12"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset12.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 12

May. 2, 2023

- Please remember to put **your name** at the top of your paper.

- **This is the last pset of the semester, with total points 90+30 (30 are bonus points).**

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 4.5 – 4.6

- Peskin & Schroeder Chap. 4.7–4.8

- Peskin & Schroeder Chap. 5

<a id="notes"></a>**Notes:**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>For discussion of S-matrix and cross section, you can also read Weinberg Vol1. Sec. 3.1, 3.2 and 3.4. Another good source is Sredicki Vol1. chap. 11, which I partially followed in my discussion.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>Decay rate: consider the decay process

<a id="eq-1"></a>

```math
p_{1} \to k_{1} + k_{2} + \cdots + k_{n} . \qquad \text{(1)}
```

Then the differential decay rate of decaying into $`n`$ final particles with one particle in the range $`d^{3} \vec{k}_{1}`$ around $`\vec{k}_{1}`$, one particle in the range $`d^{3} \vec{k}_{2}`$ around $`\vec{k}_{2}`$, and etc., is given by

<a id="eq-2"></a>

```math
d \Gamma = \frac{1}{2 E_{1}} | M |^{2} d\mu \qquad \text{(2)}
```

where $`E_{1}`$ is the energy of the decaying particle, $`M`$ is the corresponding scattering amplitude, and $`d\mu`$ is the Lorentz invariant differential measure

<a id="eq-3"></a>

```math
d\mu = ( 2 \pi )^{4} \delta^{( 4 )} ( p_{\alpha} - p_{\beta} ) \prod_{i = 1}^{n} \frac{d^{3} \vec{k}_{i}}{( 2 \pi )^{3}} \frac{1}{2 k_{i}^{0}} \qquad \text{(3)}
```

where $`p_{\alpha}`$ and $`p_{\beta}`$ denote the total momentum of the initial and final state respectively.

<div align="right"><a href="pdf/mit8_323_s23_pset12.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset12.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

The full decay rate for this process is given by

<a id="eq-4"></a>

```math
\Gamma = \frac{1}{\Lambda} \int d \Gamma \qquad \text{(4)}
```

where the integration is over all momenta. $`1 / \Lambda`$ is a numerical factor which is 1 if the final particles are all distinct. If there are a subset of $`m`$ _identical_ particles in the final state, then $`\Lambda = m`$! as the integrations over all momenta over-count the phase space.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>Cross section: consider the scattering process

<a id="eq-5"></a>

```math
p_{1} + p_{2} \to k_{1} + k_{2} + \cdots + k_{n} . \qquad \text{(5)}
```

Then the differential cross section of finding $`n`$ final particles with one particle in the range $`d^{3} \vec{k}_{1}`$ around $`\vec{k}_{1}`$, one particle in the range $`d^{3} \vec{k}_{2}`$ around $`\vec{k}_{2}`$, and etc., is given by

<a id="eq-6"></a>

```math
d\sigma = \frac{1}{4 \Sigma} | M |^{2} d\mu , \quad \Sigma = \sqrt{( p_{1} \cdot p_{2} )^{2} - m_{1}^{2} m_{2}^{2}} \qquad \text{(6)}
```

where $`M`$ is the corresponding scattering amplitude, and $`d\mu`$ is again given by (3). $`m_{1} ,m_{2}`$ are the masses of $`p_{1}`$ and $`p_{2}`$ respectively. The total cross section is given by

<a id="eq-7"></a>

```math
\sigma_{\text{ tot }} = \frac{1}{\Lambda} \int d\sigma \qquad \text{(7)}
```

where as in (4) $`1 / \Lambda`$ is a numerical factor which accounts for the over-counting of phase space if there are identical particles in the final state.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>It is often convenient to introduce

<a id="eq-8"></a>

```math
s = - ( p_{1} + p_{2} )^{2} \qquad \text{(8)}
```

which is the invariant mass square for the whole system.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">5. </span>It is often convenient to consider the center of mass frame where

<a id="eq-9"></a>

```math
\vec{p}_{1} = - \vec{p}_{2} \equiv \vec{p}_{cm} . \qquad \text{(9)}
```

The magnitude $`| \vec{p}_{CM} |`$ can be expressed in terms of $`s`$ by solving the equation

<a id="eq-10"></a>

```math
\sqrt{s} = \sqrt{\vec{p}_{cm}^{2} + m_{1}^{2}} + \sqrt{\vec{p}_{cm}^{2} + m_{2}^{2}} . \qquad \text{(10)}
```

Equation (6) can also be written as

<a id="eq-11"></a>

```math
d\sigma = \frac{| M |^{2}}{4 | \vec{p}_{cm} | \sqrt{s}} d\mu . \qquad \text{(11)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset12.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset12.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">6. </span>Two-to-two scattering: for two-to-two scattering

<a id="eq-12"></a>

```math
p_{1} + p_{2} \to k_{1} + k_{2} \qquad \text{(12)}
```

in addition to (8) it is convenient to introduce

<a id="eq-13"></a>

```math
t \equiv - ( p_{1} - k_{1} )^{2} , \quad u = - ( p_{1} - k_{2} )^{2} . \qquad \text{(13)}
```

Note that

<a id="eq-14"></a>

<!-- pdf2md:fix s + t + u = m_{1}^{2} + m_{2}^{2} + m_{1}^{\prime 2} + m_{2}^{\prime 2} \qquad \text{(14)} -->

```math
s + t + u = m_{1}^{2} + m_{2}^{2} + m_{1}^{\prime 2} + m_{2}^{\prime 2} \qquad \text{(14)}
```

where $`m_{1}^{\prime}`$ and $`m_{2}^{\prime}`$ are the masses of $`k_{1}`$ and $`k_{2}`$ respectively. In the center of mass frame, from momentum conservation, the final spatial momenta satisfy

<a id="eq-15"></a>

```math
\vec{k}_{1} = - \vec{k}_{2} \equiv \vec{k}_{cm} \qquad \text{(15)}
```

where $`| \vec{k}_{cm} |`$ can again be expressed in terms of $`s`$.

The differential cross section can be further simplified and written as

<a id="eq-16"></a>

```math
d\sigma = \frac{| M |^{2}}{6 4 \pi^{2} s} \frac{| \vec{k}_{cm} |}{| \vec{p}_{cm} |} d \Omega_{cm} \qquad \text{(16)}
```

where $`d \Omega_{cm}`$ denotes the angular part of $`d^{3} \vec{k}_{cm}`$.

</div>

<a id="problem-set-12"></a>**Problem Set 12**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**Decay of a scalar particle (20 points)**<br>
Consider a theory with two scalar fields $`\phi`$ and $`\chi`$

<a id="eq-17"></a>

```math
\mathcal{L} = - \tfrac{1}{2} ( \partial_{\mu} \phi )^{2} - \tfrac{1}{2} M^{2} \phi^{2} - \tfrac{1}{2} ( \partial_{\mu} \chi )^{2} - \tfrac{1}{2} m^{2} \chi^{2} + \tfrac{1}{2} g\phi \chi^{2} . \qquad \text{(17)}
```

Assume $`M> 2 m`$ and the coupling constant $`g`$ is small. Calculate the decay rate $`\Gamma`$ of $`\phi`$-particles to the lowest order in $`g`$.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Cross-sections (20 points)**

In this problem we consider a toy model of the process in which an electron-positron collision produces a quark-antiquark final state through an intermediate photon: $`e^{+} e^{-} \to \gamma \to q \bar{q}`$. The role of the electron and that of the positron is played by a massless scalar field $`\psi`$. The photon is represented by a massless scalar field $`\phi`$. Finally, the quarks are represented by a massive scalar field $`\chi`$. The relevant Lagrangian density is

<a id="eq-18"></a>

```math
\mathcal{L} = - \frac{1}{2} ( \partial \psi )^{2} - \frac{1}{2} ( \partial \phi )^{2} - \frac{1}{2} ( \partial \chi )^{2} - \frac{1}{2} m^{2} \chi^{2} + \frac{1}{2} g^{\prime} \phi \psi^{2} + \frac{1}{2} g\phi \chi^{2} . \qquad \text{(18)}
```

Assume that couplings $`g`$ and $`g^{\prime}`$ are small and of comparable magnitude.

<div align="right"><a href="pdf/mit8_323_s23_pset12.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset12.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Consider the process:

<a id="eq-19"></a>

```math
\psi \psi \to \chi \chi . \qquad \text{(19)}
```

Compute the total cross section to lowest order in couplings. Express your answer in terms of $`s,t,u`$ variables.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Consider the process:

<a id="eq-20"></a>

```math
\psi \psi \to \psi \psi . \qquad \text{(20)}
```

Compute the differential cross section to lowest order in couplings. Express your answer in terms of $`s,t,u`$ variables .

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">3. </span>**Rutherford scattering (30 + 10 points)**<br>
(a)–(c) Peskin & Schroeder: Prob. 4.4.

**The following part is counted as bonus (10 points)**<br>
(d) Repeat the calculation of part (c) in the relativistic regime. After averaging over the spin of the initial state and summing over the spin of the final state, show that the cross section is given by

<a id="eq-21"></a>

```math
\frac{d\sigma}{d \Omega} = \frac{\alpha^{2}}{4 | \vec{p} |^{2} \beta^{2} \sin^{2} \tfrac{\theta}{2}} \left( 1 - \beta^{2} \sin^{2} \frac{\theta}{2} \right) \qquad \text{(21)}
```

where $`\alpha = \tfrac{e^{2}}{4 \pi}`$ is the fine structure constant, $`\vec{p}`$ is the spatial momentum of the electron, and $`\beta`$ is its velocity.

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">4. </span>**Electron-Muon scattering (20+20 points)**<br>
Consider the scattering process

<a id="eq-22"></a>

```math
e^{-} + \mu^{-} \to e^{-} + \mu^{-} . \qquad \text{(22)}
```

Electron and muon have mass $`m_{e}`$ and $`m_{\mu}`$ respectively.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Calculate the scattering amplitude $`\mathcal{M}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Calculate

<a id="eq-23"></a>

```math
\frac{1}{4} \sum_{\text{ spin }} | \mathcal{M} |^{2} \qquad \text{(23)}
```

where $`\sum \text{ spin }`$ denotes average over the spins of the initial state and sum over the spins of the final state. Express your answer in terms of $`s,t,u`$ variables defined in (8) and (13).

</div>

**The following two parts are bonus parts (20 points)**<br>
(c) Calculate the differential cross section in the center of mass frame.

<div align="right"><a href="pdf/mit8_323_s23_pset12.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset12.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Obtain the differential cross section in the muon rest frame. Show that in the limit $`m_{\mu} \to \infty`$, one recovers the cross section of Rutherford scattering, equation (21).

</div>

[Hint: you can consult Sec. 5.4 of Peskin and Schroeder which contains all the key results. But you need to work out some of the intermediate steps yourself.]

</div>


---

[← Problem Set 11 Solutions](60-problem-set-11-solutions.md) · [Contents](00-contents.md) · [Problem Set 12 Solutions →](62-problem-set-12-solutions.md)
