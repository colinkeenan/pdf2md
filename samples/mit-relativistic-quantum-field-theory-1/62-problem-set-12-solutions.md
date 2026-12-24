[← Problem Set 12](61-problem-set-12.md) · [Contents](00-contents.md)

---

# Problem Set 12 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_12sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-12-solutions"></a>8.323 Problem Set 12 Solutions

**May 14, 2023**

</div>

## <a id="s-question-1-decay-of-a-scalar-particle-20-points"></a>Question 1: Decay of a Scalar Particle (20 points)

Consider a theory with 2 scalar fields $`\phi`$ and $`\chi`$,

```math
\mathcal{L} = - \frac{1}{2} ( \partial_{\mu} \phi )^{2} - \frac{1}{2} M^{2} \phi^{2} - \frac{1}{2} ( \partial_{\mu} \chi )^{2} - \frac{1}{2} m^{2} \chi^{2} + \frac{1}{2} g\phi \chi^{2}
```

Assume $`M> 2 m`$ and the coupling $`g`$ is smnall. Calculate the decay rate $`\Gamma`$ of $`\phi`$-particles to the lowest order in $`g`$.

We can read off the Feynman rules from the Lagrangian. They are $`\frac{- i}{p^{2} + M^{2} - i\epsilon}`$ for a $`\phi`$ propagator, $`\frac{- i}{p^{2} + m^{2} - i\epsilon}`$ for a $`\chi`$ propagator, and $`ig`$ for the 3-point vertex.

At leading order, the decay $`\phi \to \chi \chi`$ is given by a single diagram. Using the Feynman rules, the amplitude is simply $`\mathcal{M} = ig`$.

![Figure 1 (p. 1)](images/mit8_323_s23_pset_12sol-fig-p001-1.svg)

_Figure 1 (p. 1)_

Now we substitute this into the formula for differential decay rate in the rest frame of $`\phi`$:

```math
d \Gamma = \frac{1}{2 M} | \mathcal{M} |^{2} ( 2 \pi )^{4} \delta^{4} ( k_{1} + k_{2} - k_{\phi} ) \frac{đ^{3} \mathbf{k}_{1}}{2 \omega_{\mathbf{k}_{1}}} \frac{đ^{3} \mathbf{k}_{2}}{2 \omega_{\mathbf{k}_{2}}}
```

```math
= \frac{g^{2}}{2 M} \frac{1}{4 \omega_{\mathbf{k}}^{2}} \frac{d^{3} \mathbf{k}}{( 2 \pi )^{2}} \delta ( 2 \omega_{\mathbf{k}} - k_{\phi}^{0} ) = \frac{g^{2}}{2 M} \frac{\sqrt{E^{2} - m^{2}}}{3 2 \pi^{2} E} d E \text{ dΩ }_{2} \delta ( E - M/ 2 )
```

Performing the integrals, and multiplying by $`1 / 2`$ for identical final state particles, we have

```math
\Gamma = \frac{g^{2}}{3 2 \pi M} \sqrt{1 - \frac{4 m^{2}}{M^{2}}}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_12sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_12sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

## <a id="s-question-2-cross-sections-20-points"></a>Question 2: Cross-Sections (20 points)

In this problem we consider a toy model of the process in which an electron-positron collision produces a quark-antiquark final state through an intermediate photon: $`e^{+} e^{-} \to \gamma \to q \bar{q}`$. The role of the electron and positron is played by a massless scalar field $`\psi`$. The photon is represented by a massless scalar field $`\phi`$. Finally, quarks are represented by a massive scalar field $`\chi`$. The relevant Lagrangian density is

```math
\mathcal{L}_{L} = - \frac{1}{2} ( \partial_{\mu} \psi )^{2} - \frac{1}{2} ( \partial_{\mu} \phi )^{2} - \frac{1}{2} ( \partial_{\mu} \chi )^{2} - \frac{1}{2} m^{2} \chi^{2} + \frac{1}{2} g^{\prime} \phi \psi^{2} + \frac{1}{2} g\phi \chi^{2}
```

Assume that couplings $`g , g^{\prime}`$ are small, and of comparable magnitude.

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(a) </span>Consider the process

```math
\psi \psi \to \chi \chi
```

</div>

Compute the total cross-section to lowest order in couplings. Express your answer in terms of $`s , t , u`$. The Mandelstam variables for $`2 \to 2`$ scattering are given by

```math
s = - ( p_{1} + p_{2} )^{2} , \quad t = - ( p_{1} - p_{3} )^{2} , \quad u = - ( p_{1} - p_{4} )^{2} , \quad s + t + u = \sum_{i = 1}^{4} m_{i}^{2}
```

The Feynman rules are $`\frac{- i}{p^{2} - i\epsilon}`$ for a $`\phi`$ propagator, $`\frac{- i}{p^{2} - i\epsilon}`$ for a $`\psi`$ propagator, $`\frac{- i}{p^{2} + m^{2} - i\epsilon}`$ for a $`\chi`$ propagator, $`ig`$ for the $`\phi \chi^{2}`$ interaction, and $`ig^{\prime}`$ for the $`\phi \psi^{2}`$ interaction.

At leading order, the process $`\psi \psi \to \chi \chi`$ is given by a single $`s`$-channel diagram.

![Figure 2 (p. 2)](images/mit8_323_s23_pset_12sol-fig-p002-1.svg)

_Figure 2 (p. 2)_

Using the Feynman rules, the amplitude is

```math
\mathcal{M} = ( ig^{\prime} ) \frac{- i}{( p_{1} + p_{2} )^{2} - i\epsilon} ( ig ) = igg^{\prime} \frac{1}{s}
```

To compute the cross-section, we first work out kinematics. We can take the momentum to be

```math
k_{1} = ( E, 0 , 0 ,E ) , \quad k_{2} = ( E, 0 , 0 , - E )
```

```math
k_{3} = ( E, 0 ,k^{\prime} \sin \theta ,k^{\prime} \cos \theta ) , \quad k_{3} = ( E, 0 , - k^{\prime} \sin \theta , - k^{\prime} \cos \theta ) , \quad k^{\prime 2} : = E^{2} - m^{2}
```

In terms of the Mandelstam variables, this gives

```math
s = 4 E^{2} , \quad t = - E^{2} - k^{\prime 2} + 2 Ek^{\prime} \cos \theta , \quad u = - E^{2} - k^{\prime 2} - 2 Ek^{\prime} \cos \theta
```

The differential scattering amplitude is

```math
d\sigma = \frac{1}{6 4 \pi^{2} s} \frac{k^{\prime}}{E} | \mathcal{M} |^{2} \text{ dΩ }_{2} = \frac{g^{2} g^{\prime 2}}{6 4 \pi^{2} s} \frac{k^{\prime}}{E} \frac{1}{s^{2}} \text{ dΩ }_{2}
```

Multiplying by $`1 / 2`$ for identical final state particles and performing the angular integration, the total scattering amplitude is

```math
\sigma = \frac{1}{2} \int d \sigma = \frac{( gg^{\prime} )^{2}}{3 2 \pi s^{3}} \sqrt{1 - \frac{4 m^{2}}{s}}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_12sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_12sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a> <sup>(b) Consider the process</sup>

```math
\psi \psi \to \psi \psi
```

Compute the differential cross-section to lowest order. Express your answer in terms of $`s , t , u`$.<br>
At leading order, the process $`\psi \psi \to \psi \psi`$ is given by $`s , t , u`$-channel diagrams.

![Figure 3 (p. 3)](images/mit8_323_s23_pset_12sol-fig-p003-1.svg)

_Figure 3 (p. 3)_

<!-- pdf2md:fix \psi \quad \psi \quad \psi \quad \psi -->

```math
\psi \quad \psi \quad \psi \quad \psi
```

Using the Feynman rules, the amplitude is

```math
\mathcal{M} = ( ig ) \left[ \frac{- i}{( p_{1} + p_{2} )^{2} - i\epsilon} + \frac{- i}{( p_{1} - p_{3} )^{2} - i\epsilon} + \frac{- i}{( p_{1} - p_{4} )^{2} - i\epsilon} \right] ( ig ) = - ig^{2} \left( \frac{1}{s} + \frac{1}{t} + \frac{1}{u} \right)
```

Proceeding in the same way as (a) with the same kinematics, the differential cross section is

```math
d \sigma = \frac{g^{4}}{6 4 \pi^{2} s} \left( \frac{1}{s} + \frac{1}{t} + \frac{1}{u} \right)^{2} \text{ dΩ }_{2} = \frac{g^{4}}{6 4 \pi^{2} s} \left( 1 - \frac{4}{\sin^{2} \theta} \right)^{2} \text{ dΩ }_{2}
```

<a id="note"></a>Note: in principle, we would multiply by $`1 / 2`$ for identical particles and perform the integral for the total scattering cross section, but the $`\theta`$-integral is divergent at $`\theta = 0`$ and $`\theta = \pi`$. These are known as collinear singularities, associated with the final state particles moving along the same axis. It is related to subtleties in defining asymptotic states for massless particles, such as how to distinguish between multiple collinear massless particles with a single massless particle of the same total energy.

<div align="right"><a href="pdf/mit8_323_s23_pset_12sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_12sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

<a id="question-3"></a>**Question 3: Rutherford Scattering (30+10 points)** The cross-section for scattering of an electron by the Coulombfield of a nucleus can be computed, to lowest order, without quantizing the electromagnetic field. Instead, treat the field as a given, classical potential $`A_{\mu} ( x )`$. The interaction Hamiltonian is

```math
\mathcal{H}_{I} = \int d^{3} xe \bar{\psi} \gamma^{\mu} \psi A_{\mu}
```

where $`\psi ( x )`$ is the usual quantized Dirac field.

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(a) </span>Show the $`T`$-matrix element for electron scattering off a localized classical potential, is to lowest order

```math
\langle p^{\prime} | iT | p \rangle = - ie \bar{u} ( p^{\prime} ) \gamma^{\mu} u ( p ) \tilde{A}_{\mu} ( p^{\prime} - p )
```

where $`\tilde{A}_{\mu} ( q )`$ is the usual 4D Fourier transform of $`A_{\mu} ( x )`$.

</div>

We compute S-matrix elements:

```math
{}_{\text{ out }} \langle p^{\prime} | p \rangle_{\text{ in }} = \langle p^{\prime} | e^{- i \int d^{4} xH_{I}} | p \rangle = \langle p^{\prime} | p \rangle - ie \int d^{4} xA_{\mu} ( x ) \langle p^{\prime} | \bar{\psi} \gamma^{\mu} \psi | p \rangle + \mathcal{O} ( e^{2} )
```

```math
= \langle p^{\prime} | p \rangle - ie \int d^{4} xA_{\mu} ( x ) \bar{u} ( p^{\prime} ) \gamma^{\mu} u ( p ) e^{i ( p - p^{\prime} ) \cdot x} + \mathcal{O} ( e^{2} )
```

```math
= \langle p^{\prime} | p \rangle - ie \bar{u} ( p^{\prime} ) \gamma^{\mu} u ( p ) \tilde{A}_{\mu} ( p - p^{\prime} ) + \mathcal{O} ( e^{2} )
```

where in the second line we used the mode expansion for $`\psi ( x )`$ and $`\bar{\psi} ( x )`$.

Comparing this to the definition of the transfer matrix

```math
{}_{\text{ out }} \langle p^{\prime} | p \rangle_{\text{ in }} = \langle p^{\prime} | p \rangle + \langle p^{\prime} | iT | p \rangle
```

we find that to lowest order in $`e`$,

```math
\langle p^{\prime} | iT | p \rangle = - ie \bar{u} ( p^{\prime} ) \gamma^{\mu} u ( p ) \tilde{A}_{\mu} ( p^{\prime} - p )
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(b) </span>If $`A_{\mu} ( x )`$ is time independent, its Fourier transform contains a delta function of energy. It is then natural to define

```math
\langle p^{\prime} | iT | p \rangle : = i \mathcal{M} ( 2 \pi ) \delta ( E_{f} - E_{i} )
```

where $`E_{i}`$ and $`E_{f}`$ are the initial and final energies of the particle. We adopt a new Feynman rule for computing $`\mathcal{M}`$:

![Figure 4 (p. 4)](images/mit8_323_s23_pset_12sol-fig-p004-1.png)

_Figure 4 (p. 4)_

where $`\tilde{A}_{\mu} ( \mathbf{q} )`$ is the 3D Fourier transform of $`A_{\mu} ( x )`$. Given this definition of $`\mathcal{M}`$, show that the cross-section for scattering off a time-independent, localized potential is

```math
d\sigma = \frac{1}{| \mathbf{v}_{i} |} \frac{1}{2 E_{i}} \frac{đ^{3} \mathbf{p}_{f}}{2 E_{f}} | \mathcal{M} ( \mathbf{p}_{i} \to \mathbf{p}_{f} ) |^{2} ( 2 \pi ) \delta ( E_{f} - E_{i} )
```

</div>

where $`\mathbf{v}_{i}`$ is the particle’s initial velocity. Integrate over $`| \mathbf{p}_{f} |`$ to find a simple expression for $`d\sigma /d \Omega`$.<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_pset_12sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p5" href="pdf/mit8_323_s23_pset_12sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></span> We compute the cross section by putting our system in a large box of dimensions $`T \times V`$. Spatial momenta are discretized to multiples of $`2 \pi /L`$, therefore the density of states is $`V/ ( 2 \pi )^{3}`$. There is 1 initial state excitation and 1 final state excitation, so we compute:

```math
d\sigma = \frac{\text{ scattering probability } dP}{\text{ incident flux }} = \frac{1}{T | \mathbf{v}_{i} | /V} \frac{| \langle p_{f} | S | p_{i} \rangle |^{2}}{\langle p_{f} | p_{f} \rangle \langle p_{i} | p_{i} \rangle} \prod_{\text{ final states }} d^{3} \mathbf{p}_{f} \frac{V}{( 2 \pi )^{3}}
```

```math
= \frac{V}{T | \mathbf{v}_{i} |} \frac{( | \mathcal{M} | 2 \pi \delta ( E_{f} - E_{i} ) )^{2}}{2 E_{i} V} \frac{d^{3} \mathbf{p}_{f}}{2 E_{f} V} \frac{V}{( 2 \pi )^{3}} = \frac{1}{| \mathbf{v}_{i} |} \frac{đ^{3} \mathbf{p}_{f}}{2 E_{i} 2 E_{f}} | \mathcal{M} |^{2} 2 \pi \delta ( E_{f} - E_{i} )
```

where in the 3rd line we used that $`( 2 \pi \delta ( E_{f} - E_{i} ) )^{2} = 2 \pi \delta ( E_{f} - E_{i} ) 2 \pi \delta ( 0 ) = T 2 \pi \delta ( E_{f} - E_{i} )`$. All factors of $`T`$ and $`V`$ have cancelled out, as expected.

Finally, we integrate over $`| \mathbf{p}_{f} |`$ to obtain the differential cross section:

```math
\frac{d\sigma}{d \Omega} = \int \frac{p^{2} d p}{( 2 \pi )^{3}} \frac{1}{| \mathbf{v}_{i} |} \frac{1}{4 E_{i} E_{f}} | \mathcal{M} |^{2} 2 \pi \delta ( E_{f} - E_{i} ) = \int \frac{p^{2} d p}{( 2 \pi )^{3}} \frac{1}{| \mathbf{v}_{i} |} \frac{1}{4 E_{i}^{2}} | \mathcal{M} |^{2} \frac{E_{i}}{| \mathbf{p}_{i} |} 2 \pi \delta ( p -| \mathbf{p}_{i} | )
```

```math
= \frac{1}{4 ( 2 \pi )^{2}} \frac{| \mathbf{p}_{i} |}{E_{i} | \mathbf{v}_{i} |} | \mathcal{M} |^{2} = \frac{| \mathcal{M} |^{2}}{1 6 \pi^{2}}
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(c) </span>Specialize to the case of electron scattering from a Coulomb potential, $`A^{0} = Ze/ 4 \pi r`$. Working in the non-relativistic limit, derive the Rutherford formula,

```math
\frac{d\sigma}{d \Omega} = \frac{\alpha^{2} Z^{2}}{4 m^{2} v^{4} \sin^{4} ( \theta / 2 )}
```

</div>

Refer to (d).

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(d) </span>**Bonus.** Repeat the calculation of (c) in the relativistic regime. After averaging over the spin of the initial state and summing over the spin of the final state, show that the cross section is given by

```math
\frac{d\sigma}{d \Omega} = \frac{\alpha^{2}}{4 | \mathbf{p} |^{2} \beta^{2} \sin^{2} ( \theta / 2 )} \left( 1 - \beta^{2} \sin^{4} \frac{\theta}{2} \right)
```

where $`\alpha = e^{2} / 4 \pi`$ the fine structure constant, $`\mathbf{p}`$ the electron momentum, and $`\beta`$ its velocity.

</div>

Using the Feynman rules, the amplitude is

```math
\mathcal{M} = e \bar{u} ( p^{\prime} ) \gamma^{\mu} \tilde{A}_{\mu} ( \mathbf{p}^{\prime} - \mathbf{p} ) u ( p )
```

Therefore, the spin-summed/averaged amplitude squared is

```math
\frac{1}{2} \sum_{\text{ spin }} | \mathcal{M} |^{2} = \frac{e^{2}}{2} \tilde{A}_{\mu} ( \mathbf{p}^{\prime} - \mathbf{p} ) \tilde{A}_{\nu} ( \mathbf{p}^{\prime} - \mathbf{p} ) \sum_{s,s^{\prime}} \bar{u}_{s} ( p^{\prime} ) \gamma^{\mu} u_{s^{\prime}} ( p ) \bar{u}_{s^{\prime}} ( p ) \gamma^{\nu} u_{s} ( p^{\prime} )
```

```math
= \frac{e^{2}}{2} \tilde{A}_{\mu} ( \mathbf{p}^{\prime} - \mathbf{p} ) \tilde{A}_{\nu} ( \mathbf{p}^{\prime} - \mathbf{p} ) \operatorname{Tr} [ \gamma^{\mu} ( {p\!\!\!/} + m ) \gamma^{\nu} ( {p\!\!\!/}^{\prime} + m ) ]
```

```math
= 2 e^{2} [ 2 ( p \cdot \tilde{A} ( \mathbf{p}^{\prime} - \mathbf{p} ) ) ( p^{\prime} \cdot \tilde{A} ( \mathbf{p}^{\prime} - \mathbf{p} ) ) + ( m^{2} + p \cdot p^{\prime} ) \tilde{A}^{2} ( \mathbf{p}^{\prime} - \mathbf{p} ) ]
```

Now we specialize to a Coulomb potential, $`A^{0} = \tfrac{Ze}{4 \pi r} , A^{i} = 0`$. The Fourier transform of $`A^{0} ( x )`$ is divergent owing to the $`1 /r`$ behavior, but we can compute it by adding a ‘photon mass regulator’ $`e^{- mr}`$, and take $`m \to 0`$ in the end.

```math
A^{0} ( \mathbf{k} ) = \lim_{m \to 0} \int d^{3} \mathbf{x} e^{- i \mathbf{k} \cdot \mathbf{x}} e^{- mr} \frac{Ze}{4 \pi r} = \frac{Ze}{2} \lim_{m \to 0} \int d r d \theta r \sin \theta e^{- mr} e^{- i | \mathbf{k} | r \cos \theta}
```

```math
= \lim_{m \to 0} \frac{Ze}{| \mathbf{k} |^{2} + m^{2}} = \frac{Ze}{| \mathbf{k} |^{2}}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_12sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_12sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a> <sup>Therefore, using that Ef = Ei for a time-independent potential, we have</sup>

```math
\frac{1}{2} \sum_{\text{ spin }} | \mathcal{M} |^{2} = 2 e^{2} ( m^{2} + EE^{\prime} + \mathbf{p} \cdot \mathbf{p}^{\prime} ) \frac{Z^{2} e^{2}}{| \mathbf{p}^{\prime} - \mathbf{p} |^{4}} = \frac{Z^{2} e^{4} ( 1 - \beta^{2} \sin^{2} ( \theta / 2 ) )}{4 | \mathbf{p} |^{2} \beta^{2} \sin^{4} ( \theta / 2 )}
```

Using the result from (b), the differential cross section is thus

```math
\frac{d\sigma}{d \Omega} = \frac{1}{( 4 \pi )^{2}} \frac{1}{2} \sum_{\text{ spin }} | \mathcal{M} |^{2} = \frac{Z^{2} \alpha^{2}}{4 | \mathbf{p} |^{2} \beta^{2} \sin^{4} ( \theta / 2 )} \left( 1 - \beta^{2} \sin^{2} \frac{\theta}{2} \right)
```

In the non-relativistic limit only the first term contributes, which is the result desired in (c).

<div align="right"><a href="pdf/mit8_323_s23_pset_12sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p7" href="pdf/mit8_323_s23_pset_12sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a>

## <a id="s-question-4-electron-muon-scattering-20-20-points"></a>Question 4: Electron-Muon Scattering (20+20 points)

Consider the scattering process

```math
e^{-} + \mu^{-} \to e^{-} + \mu^{-}
```

The electron and muon have masses $`m_{e}`$ and $`m_{\mu}`$, respectively.

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(a) </span>Calculate the scattering amplitude $`\mathcal{M}`$.

</div>

At leading order, the process $`\psi \psi \to \chi \chi`$ is given by a single $`t`$-channel diagram.

![Figure 5 (p. 7)](images/mit8_323_s23_pset_12sol-fig-p007-1.svg)

_Figure 5 (p. 7)_

Using the Feynman rules, the amplitude is

```math
\mathcal{M} = - ie^{2} \frac{1}{t + i\epsilon} [ \bar{u}_{s_{1}^{\prime}} ( p_{1}^{\prime} ) \gamma^{\mu} u_{s_{1}} ( p_{1} ) ] [ \bar{u}_{s_{2}^{\prime}} ( p_{2}^{\prime} ) \gamma_{\mu} u_{s_{2}} ( p_{2} ) ]
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(b) </span>Calculate $`\tfrac{1}{4}_{\text{ spin }} | \mathcal{M} |^{2}`$, averaging over the spins of the initial state, and summing over the spins of the final state. Express your answer in terms of $`\sum s , t , u`$.

</div>

Squaring the amplitude, summing over final spins, and averaging over initial spins, we have

```math
\frac{1}{4} \sum_{s_{1} ,s_{2} ,s_{1}^{\prime} ,s_{2}^{\prime}} | \mathcal{M} |^{2} = \frac{e^{4}}{4 t^{2}} \sum_{s_{1} ,s_{2} ,s_{1}^{\prime} ,s_{2}^{\prime}} [ \bar{u}_{s_{1}^{\prime}} ( p_{1}^{\prime} ) \gamma^{\mu} u_{s_{1}} ( p_{1} ) \bar{u}_{s_{1}} ( p_{1} ) \gamma^{\mu} u_{s_{1}^{\prime}} ( p_{1}^{\prime} ) ] [ \bar{u}_{s_{2}^{\prime}} ( p_{2}^{\prime} ) \gamma_{\mu} u_{s_{2}} ( p_{2} ) \bar{u}_{s_{2}} ( p_{2} ) \gamma_{\mu} u_{s_{2}^{\prime}} ( p_{2}^{\prime} ) ]
```

```math
= \frac{e^{4}}{t^{2}} \operatorname{Tr} [ \gamma^{\mu} \Lambda_{+} ( p_{1} ) \gamma^{\nu} \Lambda_{+} ( p_{1}^{\prime} ) ] \operatorname{Tr} [ \gamma_{\mu} \Lambda_{+} ( p_{2} ) \gamma_{\nu} \Lambda_{+} ( p_{2}^{\prime} ) ]
```

```math
= \frac{4 e^{4}}{t^{2}} [ ( m_{e}^{2} + p_{1} \cdot p_{1}^{\prime} ) \eta^{\mu \nu} - p_{1}^{\mu} p_{1}^{\prime \nu} - p_{1}^{\nu} p_{1}^{\prime \mu} ] [ ( m_{\mu}^{2} + p_{2} \cdot p_{2}^{\prime} ) \eta_{\mu \nu} - p_{2 \mu} p_{2 \nu}^{\prime} - p_{2 \nu} p_{2 \mu}^{\prime} ]
```

```math
= \frac{8 e^{4}}{t^{2}} ( p_{1} \cdot p_{2} p_{1}^{\prime} \cdot p_{2}^{\prime} + p_{1} \cdot p_{2}^{\prime} p_{1}^{\prime} \cdot p_{2} + m_{e}^{2} p_{2} \cdot p_{2}^{\prime} + m_{\mu}^{2} p_{1} \cdot p_{1}^{\prime} + 2 m_{e}^{2} m_{\mu}^{2} )
```

```math
= \frac{8 e^{4}}{t^{2}} \left( \frac{s^{2}}{4} + \frac{u^{2}}{4} - ( m_{e}^{2} + m_{\mu}^{2} ) ( s + u ) + \frac{3}{2} ( m_{e}^{2} + m_{\mu}^{2} )^{2} \right)
```

In the second line we use the identity $`{}_{s} u_{s} ( p ) \bar{u}_{s} ( p ) = \Lambda_{+} ( p ) = i ( i {p\!\!\!/} + m )`$. In the third line, we use the gamma trace identities $`\sum`$

```math
\operatorname{Tr} ( \gamma^{\mu} ) = \operatorname{Tr} ( \gamma^{\mu} \gamma^{\nu} \gamma^{\rho} ) = 0 , \quad \operatorname{Tr} ( \gamma^{\mu} \gamma^{\nu} ) = 4 \eta^{\mu \nu} , \quad \operatorname{Tr} ( \gamma^{\mu} \gamma^{\nu} \gamma^{\rho} \gamma^{\sigma} ) = 4 ( \eta^{\mu \nu} \eta^{\rho \sigma} - \eta^{\mu \rho} \eta^{\nu \sigma} + \eta^{\mu \sigma} \eta^{\nu \rho} )
```

in order to simplify

```math
\operatorname{Tr} [ \gamma^{\mu} ( i {p\!\!\!/} + m ) \gamma^{\nu} ( i {q\!\!\!/} + m ) ] = \eta^{\mu \nu} ( 4 m^{2} + p \cdot q ) - 4 p^{\mu} q^{\nu} - 4 p^{\nu} q^{\mu}
```

In the last line, we use the Mandelstam identities

```math
s = - ( p_{1} + p_{2} )^{2} = m_{e}^{2} + m_{\mu}^{2} - 2 p_{1} \cdot p_{2} , \quad u = - ( p_{1} - p_{2}^{\prime} )^{2} = m_{e}^{2} + m_{\mu}^{2} + 2 p_{1} \cdot p_{2}^{\prime}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_12sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p8" href="pdf/mit8_323_s23_pset_12sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a>

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(c) </span>**Bonus.** Calculate the differential cross-section in the center of mass frame.

</div>

We first work out kinematics. In the center of mass frame, we can take the momenta to be

```math
p_{1} = ( E_{1} , 0 , 0 ,p ) , \quad p_{2} = ( E_{2} , 0 , 0 , - p )
```

```math
p_{1}^{\prime} = ( E_{1} , 0 ,p \sin \theta ,p \cos \theta ) , \quad p_{2}^{\prime} = ( E_{2} , 0 , - p \sin \theta , - p \cos \theta ) , \quad p^{\prime 2} : = E^{2} - m^{2}
```

In terms of Mandelstam variables,

```math
s = - ( p_{1} + p_{2} )^{2} = E_{\text{ cm }}^{2} = ( E_{1} + E_{2} )^{2}
```

```math
t = - ( p_{1} - p_{1}^{\prime} )^{2} = 2 p^{2} ( \cos \theta - 1 )
```

```math
u = - ( p_{1} - p_{2}^{\prime} )^{2} = ( E_{2} - E_{1} )^{2} - 2 p^{2} ( \cos \theta + 1 )
```

In the center of mass frame, the spin-summed/averaged differential cross-section is

```math
\left( \frac{d\sigma}{d \Omega} \right)_{\text{ cm }} = \frac{1}{6 4 \pi^{2} s} \frac{| \mathbf{p}_{1}^{\prime} |}{| \mathbf{p}_{1} |} \frac{1}{4} \sum | \mathcal{M} |^{2}
```

```math
= \frac{e^{4}}{8 \pi^{2} st^{2}} \left( \frac{s^{2}}{4} + \frac{u^{2}}{4} - ( m_{e}^{2} + m_{\mu}^{2} ) ( s + u ) + \frac{3}{2} ( m_{e}^{2} + m_{\mu}^{2} )^{2} \right)^{2}
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(d) </span>**Bonus.** Obtain the differential cross-section in the muon rest frame. Show that in the limit $`m_{\mu} \to \infty`$, one recovers the cross section of Rutherford scattering.

</div>

In the muon rest frame, the kinematics becomes

```math
p_{1} = ( E_{1} , 0 , 0 ,p ) , \quad p_{2} = ( m_{\mu} , 0 , 0 , 0 )
```

```math
p_{1}^{\prime} = ( E_{1}^{\prime} , 0 ,p^{\prime} \sin \theta ,p^{\prime} \cos \theta ) , \quad p_{2}^{\prime} = ( E_{1} - E_{1}^{\prime} + m_{\mu} , 0 , - p^{\prime} \sin \theta ,p - p^{\prime} \cos \theta )
```

The Lorentz-invariant differential cross section is given by

```math
d\sigma = \frac{1}{4 E_{A} E_{B} | v_{A} - v_{B} |} \frac{1}{4} \sum_{\text{ spin }} | \mathcal{M} |^{2} d \Pi_{\text{ LIPS }}
```

The spin-summed/averaged amplitude is given in (b). In the muon rest frame,

```math
E_{1} E_{2} | v_{1} - v_{2} | = | E_{1} p_{2}^{z} - E_{2} p_{1}^{z} | = m_{\mu} p
```

The final state phase space factor is

```math
d \Pi_{\text{ LIPS }} = ( 2 \pi )^{4} \delta^{4} ( p_{1} + p_{2} - p_{1}^{\prime} - p_{2}^{\prime} ) \frac{đ^{3} \mathbf{p}_{1}^{\prime}}{2 E_{1}^{\prime}} \frac{đ^{3} \mathbf{p}_{2}^{\prime}}{2 E_{2}^{\prime}} = \frac{1}{( 2 \pi )^{2}} \frac{1}{4 E_{1}^{\prime} E_{2}^{\prime}} \delta ( E_{1} + m_{\mu} - E_{1}^{\prime} - E_{2}^{\prime} ) p^{\prime 2} d p^{\prime} \text{ dΩ }_{2}
```

for $`E_{1}^{\prime 2} = m_{e}^{2} + p^{\prime 2}`$, and $`E_{2}^{\prime 2} = m_{\mu}^{2} + | \mathbf{p}_{1}^{\prime} - \mathbf{p}_{1} |^{2} = m_{\mu}^{2} + p^{\prime 2} + p^{2} - 2 pp^{\prime} \cos \theta`$.

Now we take the limit as $`m_{\mu}^{2} \to \infty`$. We have $`E_{2}^{\prime} \approx m_{\mu}`$,therefore the delta function imposes $`E_{1} \approx E_{1}^{\prime}`$, thus $`p \approx p^{\prime}`$. The final state phase factor simplifies to

```math
d \Pi_{\text{ LIPS }} \approx \frac{1}{1 6 \pi^{2}} \frac{p}{m_{\mu}} \text{ dΩ }_{2}
```

The leading $`m_{\mu}`$ dependence from the amplitude is

```math
\frac{1}{4} \sum_{\text{ spin }} | \mathcal{M} |^{2} = \frac{8 e^{4}}{t^{2}} ( p_{1} \cdot p_{2} p_{1}^{\prime} \cdot p_{2}^{\prime} + p_{1} \cdot p_{2}^{\prime} p_{1}^{\prime} \cdot p_{2} + m_{e}^{2} p_{2} \cdot p_{2}^{\prime} + m_{\mu}^{2} p_{1} \cdot p_{1}^{\prime} + 2 m_{e}^{2} m_{\mu}^{2} )
```

```math
\approx \frac{e^{4} m_{\mu}^{2}}{2 p^{4} \sin^{4} ( \theta / 2 )} ( 2 E_{1}^{2} - m_{e}^{2} - E_{1}^{2} + p^{2} \cos \theta + 2 m_{e}^{2} )
```

```math
= \frac{e^{4} m_{\mu}^{2}}{2 p^{4} \sin^{4} ( \theta / 2 )} ( 2 E_{1}^{2} - 2 p^{2} \sin^{2} ( \theta / 2 ) ) = \frac{e^{4} m_{\mu}^{2}}{\beta p^{2} \sin^{4} ( \theta / 2 )} ( 1 - \beta^{2} \sin^{2} ( \theta / 2 ) ) , \quad \beta = p/E_{1}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_12sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p9" href="pdf/mit8_323_s23_pset_12sol.pdf#page=9" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a>

Putting everything together, the differential cross section in the muon rest frame for $`m_{\mu}^{2} \to \infty`$ is

```math
\frac{d\sigma}{d \Omega} = \frac{1}{4 m_{\mu} p} \frac{1}{1 6 \pi^{2}} \frac{p}{m_{\mu}} \frac{1}{4} \sum_{\text{ spin }} | \mathcal{M} |^{2} \approx \frac{\alpha^{2}}{4 p^{2} \beta^{2} \sin^{4} ( \theta / 2 )} ( 1 - \beta^{2} \sinh^{2} ( \theta / 2 ) )
```

This matches the result from Problem 3.


---

[← Problem Set 12](61-problem-set-12.md) · [Contents](00-contents.md)
