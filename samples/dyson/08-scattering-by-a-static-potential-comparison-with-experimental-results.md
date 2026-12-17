[← General Theory of Free Particle Scattering](07-general-theory-of-free-particle-scattering.md) · [Typist’s Afterword →](09-typist-s-afterword.md)

---

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p118" href="book.pdf#page=124" target="_blank" title="This page in the PDF"><sup>[p. 118]</sup></a>

# Scattering By A Static Potential. Comparison With Experimental Results.

Consider the <a id="ix-244">scattering</a> of an electron by a time-independent electrostatic potential

<a id="eq-625"></a>

```math
V ( r ) = \frac{1}{( 2 \pi )^{3}} \int d^{3} \boldsymbol{q} V ( \boldsymbol{q} ) e^{i \boldsymbol{q} \cdot \boldsymbol{r}} \qquad \text{(625)}
```

Then (543) gives the matrix element for scattering without radiative corrections (compare (625) and (534))

<a id="eq-626"></a>

```math
M_{0} = 2 \pi i \frac{e}{\hbar c} ( u^{\prime *} u ) V ( \boldsymbol{q} ) \delta ( q_{0} ) \qquad \text{(626)}
```

Non-radiative scattering occurs only between states for which

<a id="eq-627"></a>

```math
q_{0} = 0 , \quad | \boldsymbol{p} | = | \boldsymbol{p}^{\prime} | \qquad \text{(627)}
```

The cross-section for scattering between the states (542), per element of solid angle $`d \Omega`$ in the direction of $`p^{\prime}`$, is without radiative corrections

<a id="eq-628"></a>

```math
\sigma_{0} = \left( \frac{em}{2 \pi \hbar^{2}} \right)^{2} | u^{\prime *} u |^{2} | V ( \boldsymbol{q} ) |^{2} d \Omega \qquad \text{(628)}
```

This follows immediately from (626) using (627), using the prescription derived on page 29, when we treated the Møller scattering the first time. The procedure is as follows:<sup><a id="fnref-82" href="#fn-82">82</a></sup>

```math
w_{S} = \frac{c | M_{0} |^{2}}{2 \pi \delta ( q_{0} )} = 2 \pi \frac{e^{2}}{\hbar^{2} c} | u^{\prime *} u |^{2} | V ( \boldsymbol{q} ) |^{2} \delta ( q_{0} )
```

```math
\rho dE = \frac{mc^{2}}{E} \frac{d^{3} \boldsymbol{p}}{( 2 \pi )^{3}} \quad EdE = \hbar^{2} c^{2} pdp \quad d^{3} \boldsymbol{p} = p^{2} dpd \Omega
```

```math
\rho = \frac{mc^{2}}{E} \frac{p^{2}}{( 2 \pi )^{3}} \frac{dp}{dE} d \Omega = \frac{mp}{\hbar^{2} ( 2 \pi )^{3}} d \Omega \quad \delta ( q_{0} ) = \hbar c\delta ( E )
```

```math
w = \frac{2 \pi e^{2}}{\hbar^{2} c} \hbar c \frac{mp}{\hbar^{2} ( 2 \pi )^{3}} d \Omega | u^{\prime *} u |^{2} | V ( \boldsymbol{q} ) |^{2} = \frac{e^{2} mp}{( 2 \pi )^{2} \hbar^{3}} d \Omega | u^{\prime *} u |^{2} | V ( \boldsymbol{q} ) |^{2}
```

```math
\sigma = \frac{wV}{v} \quad V = \frac{mc^{2}}{E} \quad v = \frac{c^{2} \hbar p}{E}
```

```math
\sigma = \frac{e^{2} mp}{( 2 \pi )^{2} \hbar^{3}} \frac{mc^{2}}{E} \frac{E}{c^{2} \hbar p} d \Omega | u^{\prime *} u |^{2} | V ( \boldsymbol{q} ) |^{2} = \left( \frac{em}{2 \pi \hbar^{2}} \right)^{2} d \Omega | u^{\prime *} u |^{2} | V ( \boldsymbol{q} ) |^{2}
```

Summing over the final spin states, and averaging over the initial spin states, we have

<a id="eq-629"></a>

```math
\begin{aligned} \tfrac{1}{2} \sum_{u} \sum_{u^{\prime}} | u^{\prime *} u |^{2} &= \tfrac{1}{2} \frac{1}{( 2 i\mu )^{2}} \operatorname{Spur} \left\{ ( {p\!\!\!/} + i\mu ) \gamma_{4} ( {p\!\!\!/}^{\prime} + i\mu ) \gamma_{4} \right\} \\ &= \frac{1}{2 \mu^{2}} \left\{ \mu^{2} + p_{0} p_{0}^{\prime} + \boldsymbol{p} \cdot \boldsymbol{p}^{\prime} \right\} = \frac{1}{2 \mu^{2}} \left\{ 2 p_{0}^{2} - \tfrac{1}{2} | \boldsymbol{q} |^{2} \right\} \\ &= \frac{p_{o}^{2}}{\mu^{2}} \left\{ 1 - \tfrac{1}{4} \frac{| \boldsymbol{p} |^{2} - 2 \boldsymbol{p} \cdot \boldsymbol{p}^{\prime} + | \boldsymbol{p}^{\prime} |^{2}}{p_{0}^{2}} \right\} = \frac{p_{o}^{2}}{\mu^{2}} \left( 1 - \beta^{2} \sin^{2} \frac{\theta}{2} \right) \end{aligned} \qquad \text{(629)}
```

<div align="right"><a href="book.pdf#page=124" target="_blank" title="This page in the PDF"><sup>[p. 118]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p119" href="book.pdf#page=125" target="_blank" title="This page in the PDF"><sup>[p. 119]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

where $`\theta`$ is the angle between $`p`$ and $`p^{\prime}`$, and

<a id="eq-630"></a>

```math
\beta = \frac{| \boldsymbol{p} |}{p_{0}} = \frac{v}{c} \qquad \text{(630)}
```

where $`v`$ is the velocity of the incident electron. Hence the cross-section for an unpolarized electron beam is

<a id="eq-631"></a>

```math
\overline{\sigma}_{0} = \left( \frac{eE}{2 \pi \hbar^{2} c^{2}} \right)^{2} \left( 1 - \beta^{2} \sin^{2} \frac{\theta}{2} \right) | V ( \boldsymbol{q} ) |^{2} d \Omega \qquad \text{(631)}
```

where $`E`$ is the energy of the incident electron.

The second-order radiative correction to $`M_{0}`$ is given by (617), which in this case becomes

<a id="eq-632"></a>

```math
M_{2} + M_{2}^{\prime} = - \frac{\alpha}{3 \pi} \left\{ \log \frac{\mu}{2 r} + \tfrac{1 1}{2 4} - \tfrac{1}{5} \right\} \frac{q^{2}}{\mu^{2}} M_{0} - \frac{\alpha}{2} \frac{e}{\hbar c\mu} ( u^{\prime *} {q\!\!\!/} u ) V ( \boldsymbol{q} ) \delta ( q_{0} ) \qquad \text{(632)}
```

This gives a second order correction to the cross-section $`\sigma_{0}`$ according to (621). The total non-radiative cross-section, for <a id="ix-242">scattering</a> without the emission of a photon of energy greater than $`\Delta E`$, becomes

<a id="eq-633"></a>

```math
\begin{aligned} \sigma_{N} &= \sigma_{0} + \sigma_{2 N} \\ &= \left( \frac{em}{2 \pi \hbar^{2}} \right)^{2} | V ( \boldsymbol{q} ) |^{2} d \Omega \left| \left\{ 1 - \frac{\alpha}{3 \pi} \left( \log \frac{\mu}{2 r} + \tfrac{1 1}{2 4} - \tfrac{1}{5} \right) \frac{q^{2}}{\mu^{2}} \right\} ( u^{\prime *} u ) + \frac{i\alpha}{4 \pi \mu} ( u^{\prime *} {q\!\!\!/} u ) \right|^{2} \end{aligned} \qquad \text{(633)}
```

Summing and averaging over the spin-states

<a id="eq-634"></a>

```math
\begin{aligned} \tfrac{1}{2} \sum_{u} \sum_{u^{\prime}} ( u^{\prime *} {q\!\!\!/} u ) ( u^{*} u^{\prime} ) &= \frac{1}{2 ( 2 i\mu )^{2}} \operatorname{Spur} \left\{ ( {p\!\!\!/} + i\mu ) \gamma_{4} ( {p\!\!\!/}^{\prime} + i\mu ) \gamma_{4} {q\!\!\!/} \right\} \\ &= - \frac{1}{8 \mu^{2}} \operatorname{Spur} \left\{ i\mu \left( {p\!\!\!/} \gamma_{4} \gamma_{4} {q\!\!\!/} + \gamma_{4} {p\!\!\!/}^{\prime} \gamma_{4} {q\!\!\!/} \right) \right\} = - \frac{1}{8 \mu^{2}} \operatorname{Spur} \left\{ i\mu ( {p\!\!\!/} {p\!\!\!/}^{\prime} - {p\!\!\!/} {p\!\!\!/} - {p\!\!\!/}^{\prime} {p\!\!\!/}^{\prime} + {p\!\!\!/}^{\prime} {p\!\!\!/} ) \right\} \\ &= - \frac{1}{8 \mu^{2}} \operatorname{Spur} \left\{ i\mu ( {p\!\!\!/}^{\prime} - {p\!\!\!/} ) ( {p\!\!\!/}^{\prime} - {p\!\!\!/} ) \right\} = \frac{i}{2 \mu} q^{2} \end{aligned} \qquad \text{(634)}
```

Hence for an unpolarized electron beam the non-radiative cross-section is

<a id="eq-635"></a>

```math
\overline{\sigma}_{N} = \left( 1 - \frac{2 \alpha}{3 \pi} \left( \log \frac{\mu}{2 r} + \tfrac{1 1}{2 4} - \tfrac{1}{5} \right) \frac{q^{2}}{\mu^{2}} \right) \overline{\sigma}_{0} - \left( \frac{em}{2 \pi \hbar^{2}} \right)^{2} | V ( \boldsymbol{q} ) |^{2} d \Omega \frac{\alpha}{4 \pi} \frac{q^{2}}{\mu^{2}} \qquad \text{(635)}
```

Since we are working only to order $`q^{2}`$ in the radiative corrections, the second term in (635) may be replaced by

<a id="eq-636"></a>

```math
- \frac{\alpha}{4 \pi} \frac{q^{2}}{\mu^{2}} \overline{\sigma}_{0} \qquad \text{(636)}
```

and then we find

<a id="eq-637"></a>

```math
\sigma_{N} = \left( 1 - \frac{2 \alpha}{3 \pi} \left( \log \frac{mc^{2}}{2 \Delta E} + \tfrac{5}{6} - \tfrac{1}{5} \right) \frac{q^{2}}{\mu^{2}} \right) \overline{\sigma}_{0} \qquad \text{(637)}
```

Formulae (628) and (631) are exact for electrons of any energy; while (632) and (637) are valid only for slow electrons, terms of order higher than $`\alpha q^{2}`$ being neglected.

To remove the dependence of (637) on $`r`$ we must consider the cross-section for scattering with emission of a photon of frequency greater than $`r`$. Since the electron is now considered to be slow, the maximum possible energy of the photon is

<a id="eq-638"></a>

```math
\hbar ck_{\max} = E - mc^{2} \approx \frac{\hbar^{2}}{2 m} | \boldsymbol{p} |^{2} \qquad \text{(638)}
```

and therefore for all possible photons the momentum $`\hbar | \boldsymbol{k}^{\prime} |`$ will be very small compared with the electron momentum $`\hbar | \boldsymbol{p} |`$.<sup><a id="fnref-83" href="#fn-83">83</a></sup> Thus the recoil of the electron, arising from the momentum carried off by the photon,<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="book.pdf#page=125" target="_blank" title="This page in the PDF"><sup>[p. 119]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p120" href="book.pdf#page=126" target="_blank" title="This page in the PDF"><sup>[p. 120]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup></span> can always be neglected. The matrix element and probability for radiative scattering will be given by (618) and (620), even when the photon takes away a large fraction of the kinetic energy of the electron.

We imagine a scattering experiment in which only the direction of the emerging electron is measured and not its energy. Then the radiative <a id="ix-53">cross-section</a> $`\overline{\sigma}_{R}`$ will measure the total probability of scattering the electron into a <a id="ix-15">solid</a> angle $`d \Omega`$ with emission of a photon having any frequency between the lower limit $`r`$ and the upper limit $`k_{\max}`$ given by (638). The observed cross-section will be

<a id="eq-639"></a>

```math
\sigma_{T} = \overline{\sigma}_{N} + \overline{\sigma}_{R} \qquad \text{(639)}
```

with the same low-frequency cut-off $`r`$ in both $`\overline{\sigma}_{N}`$ and $`\overline{\sigma}_{R}`$. Thus $`\sigma_{T}`$ gives the cross-section for scattering into a given solid angle $`d \Omega`$ with or without photon emission. Being directly observed, $`\sigma_{T}`$ must be divergence-free and independent of $`r`$.

In the radiative scattering process we may take the final momentum of the electron to be $`\lambda \hbar p^{\prime}`$ where $`0 <\lambda < 1`$ and $`p^{\prime}`$ satisfies (627). Instead of (627) the conservation of energy now gives by (638)

<a id="eq-640"></a>

```math
\hbar | \boldsymbol{p} |^{2} ( 1 - \lambda^{2} ) = 2 mc | \boldsymbol{k}^{\prime} | \qquad \text{(640)}
```

According to (620), the probability for scattering the electron into a state $`\lambda \hbar p^{\prime}`$, with emission of a photon in any direction with frequency in the range $`( k^{\prime} ,k^{\prime} + dk^{\prime} )`$ is

<a id="eq-641"></a>

```math
w_{R} ( k^{\prime} ) = \frac{2 \alpha}{3 \pi} \frac{dk^{\prime}}{k^{\prime}} \frac{| \boldsymbol{p} - \lambda \boldsymbol{p}^{\prime} |^{2}}{\mu^{2}} | M_{0} |^{2} \qquad \text{(641)}
```

This corresponds to a differential cross-section

<a id="eq-642"></a>

```math
\sigma_{R} ( k^{\prime} ) = \frac{2 \alpha}{3 \pi} \frac{dk^{\prime}}{k^{\prime}} \frac{| \boldsymbol{p} - \lambda \boldsymbol{p}^{\prime} |^{2}}{\mu^{2}} \lambda \left( \frac{eE}{2 \pi \hbar^{2} c^{2}} \right)^{2} | V ( p - \lambda p^{\prime} ) |^{2} d \Omega \qquad \text{(642)}
```

for scattering into the solid angle $`d \Omega`$, neglecting now the term in $`\beta`$ which appeared in (631) since (642) is itself of order $`\alpha \beta^{2}`$ and higher terms are neglected. The factor $`\lambda`$ comes in from $`\frac{p_{\text{ final }}}{p^{\prime}}`$ . According to (640)

<a id="eq-643"></a>

```math
\frac{dk^{\prime}}{k^{\prime}} = - \frac{2 \lambda d\lambda}{1 - \lambda^{2}} \qquad \text{(643)}
```

Hence the radiative cross-section integrated over the quantum frequency is

<a id="eq-644"></a>

```math
\overline{\sigma}_{R} = \frac{2 \alpha}{3 \pi} \int_{0}^{\lambda_{m}} \frac{2 \lambda^{2} d\lambda}{1 - \lambda^{2}} \frac{| \boldsymbol{p} - \lambda \boldsymbol{p}^{\prime} |^{2}}{\mu^{2}} \left( \frac{eE}{2 \pi \hbar^{2} c^{2}} \right)^{2} | V ( p - \lambda p^{\prime} ) |^{2} d \Omega \qquad \text{(644)}
```

where by (640) and (638)

<a id="eq-645"></a>

```math
\lambda_{m} = \sqrt{1 - \frac{r}{k_{\max}}} = \sqrt{1 - \frac{\Delta E}{T}} \qquad \text{(645)}
```

$`T`$ is the initial kinetic energy of the electron given by (638).

Now we can combine (637) and (644) to give by (639) and (629)

<a id="eq-646"></a>

```math
\begin{aligned} \sigma_{T} &= \left( 1 - \frac{2 \alpha}{3 \pi} \left( \log \frac{mc^{2}}{2 T} + \tfrac{5}{6} - \tfrac{1}{5} \right) 4 \beta^{2} \sin^{2} \frac{\theta}{2} \right) \overline{\sigma}_{0} \\ & \quad + \frac{2 \alpha}{3 \pi} \left( \frac{e}{2 \pi \hbar c} \right)^{2} d \Omega \times \int_{0}^{1} \frac{2 \lambda d\lambda}{1 - \lambda^{2}} \left\{ \lambda | \boldsymbol{p} - \lambda \boldsymbol{p}^{\prime} |^{2} | V ( p - \lambda p^{\prime} ) |^{2} -| \boldsymbol{p} - \boldsymbol{p}^{\prime} |^{2} | V ( p - p^{\prime} ) |^{2} \right\} \end{aligned} \qquad \text{(646)}
```

Here we used the following trick: the integral over $`\lambda`$ blows up at $`\lambda = 1`$. Therefore we subtract from the numerator its value at $`\lambda = 1`$, which makes the integral behave decently and permits us to change the upper limit from $`\lambda_{m}`$ to 1, for small $`\Delta E`$’s. We also have to add then the integrand with the numerator having $`\lambda = 1`$; this gives then a logarithmic term which combines with (637) to give the first part of (646).

<div align="right"><a href="book.pdf#page=126" target="_blank" title="This page in the PDF"><sup>[p. 120]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p121" href="book.pdf#page=127" target="_blank" title="This page in the PDF"><sup>[p. 121]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

Formula (646) gives a result of the form

<a id="eq-647"></a>

```math
\sigma_{T} = \left( 1 - \frac{8 \alpha}{3 \pi} \beta^{2} \sin^{2} \frac{\theta}{2} \left\{ \log \frac{mc^{2}}{2 T} + f ( \theta ) \right\} \right) \overline{\sigma}_{0} \qquad \text{(647)}
```

where for low velocities $`f ( \theta )`$ is independent of $`T`$ and of order 1 compared to the logarithm. For any special potential $`f ( \theta )`$ can be calculated.

From (647) we see that the observable radiative correction is not of order $`\alpha`$ but of order

<a id="eq-648"></a>

```math
\alpha \left( \frac{v}{c} \right)^{2} \log \left( \frac{c}{v} \right) \qquad \text{(648)}
```

which is much smaller if $`v`$ is not relativistic. Thus the correction _cannot be observed at all_ in a non-relativistic scattering experiment. In the relativistic region the effect is actually of order $`\alpha`$ as indicated by (647), but the correct formula is then enormously more complicated.

The exact formulae in both non-relativistic and relativistic cases have been published by J. Schwinger, _Phys. Rev._ **76** (1949) 790.

An experimental test in the relativistic range is just on the limits of the possible. See Lyman, Hanson and Scott, _Phys. Rev._ **84** (1951) 626. Scattering of 15 MeV electrons by nuclei were measured with very good energy-resolution, $`\Delta E/E`$ being 1 - 3 %. In this case it was _only_ the <a id="ix-51">non-radiative</a> <a id="ix-55">cross-section</a> $`\overline{\sigma}_{N}`$ that was observed, and so the radiative correction given by the relativistic form of (637) becomes quite large. In fact the radiative correction in $`\overline{\sigma}_{N}`$ in the relativistic range becomes of the order

<a id="eq-649"></a>

```math
\alpha \left\{ \log \frac{\Delta E}{E} \right\} \left\{ \log \frac{E}{mc^{2}} \right\} \qquad \text{(649)}
```

according to Schwinger, _Phys. Rev._ **76**, 813, Eq. (2.105) (with misprint $`K`$ for $`k`$, in my notation $`\mu`$.) In the conditions of the experiment of Lyman-Hanson-Scott (649) becomes of the order 5% and was clearly observed, the experimental errors being $`\sim 2`$%. However, (649) arises mainly from the low-energy virtual photons, with energies going down to $`\Delta E`$. What is observed is just the decrease in the non-radiative cross-section due to the competition of radiative scattering with energy-loss in the range $`[ \Delta E,E ]`$. Thus the measurement of (649) by LHS is actually only a very inaccurate measurement of the cross-section for bremsstrahlung, which could be observed much more accurately by observing the photons which are really emitted.

The theoretically interesting part of the radiative corrections is the part which is not just the effect of real bremsstrahlung. This part is given by the terms in $`\overline{\sigma}_{N}`$ which are of order 1 compared with the $`\log ( \Delta E/E )`$ appearing in (649). For example, we would have to observe with sufficient accuracy to see the terms $`( \tfrac{5}{6} - \tfrac{1}{5} )`$ in (637) if we wished to verify the theoretical radiative corrections at low velocities. In the relativistic range the “genuine” radiative corrections are of order

<a id="eq-650"></a>

```math
\alpha \log \left( \frac{E}{mc^{2}} \right) \qquad \text{(650)}
```

instead of (649), i.e. about 2% in the LHS experiment. To detect such effects is already possible, but to observe them accurately in a scattering experiment seems not very hopeful.

This is all we can say at present about radiative corrections to scattering by an electrostatic potential.

## <a id="s-a-the-magnetic-moment-of-the-electron"></a>A. The Magnetic Moment of the Electron

The scattering by an electrostatic potential, the two terms in (617) were lumped together. Both gave contributions of the same order of magnitude, $`\alpha ( q^{2} /\mu^{2} )`$ in the cross section. What then is the meaning of the special form of the second term in (617)? This term has no infra-red divergence and therefore should be particularly simple to interpret experimentally.

<div align="right"><a href="book.pdf#page=127" target="_blank" title="This page in the PDF"><sup>[p. 121]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p122" href="book.pdf#page=128" target="_blank" title="This page in the PDF"><sup>[p. 122]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

Consider <a id="ix-243">scattering</a> of a slow electron by a slowly-varying<sup><a id="fnref-84" href="#fn-84">84</a></sup> magnetic field. The potentials (534) can then be taken to be a pure vector potential, so that

<a id="eq-651"></a>

```math
e_{4} ( q ) = 0 \qquad \text{(651)}
```

The matrix elements of $`\gamma_{1} ,\gamma_{2} ,\gamma_{3}`$ between positive energy electron states are of the order $`( v/c )`$. Hence $`M_{0}`$ given by (543) is of order $`( v/c )`$. The first term in (617) is thus of the order $`\alpha ( v/c )^{3}`$ while the second is of order $`\alpha ( v/c )`$. Therefore the second term in (617) is the main term in considering magnetic effects, and the first term can be ignored. The meaning of the second term must be a change in the _magnetic properties_ of a non-relativistic electron.

As we saw in discussing the Dirac equation, (Eq’s (99) and (100)), an electron by virtue of its charge $`( - e )`$ behaves in non-relativistic approximation as if it had a magnetic moment

<a id="eq-652"></a>

```math
M = - \frac{e \hbar}{2 mc} \qquad \text{(652)}
```

This moment has an energy of interaction with an external Maxwell field $`( \boldsymbol{E} , \boldsymbol{H} )`$ given by

<a id="eq-653"></a>

```math
H_{M} = - M ( \boldsymbol{\sigma} \cdot \boldsymbol{H} - i \boldsymbol{\alpha} \cdot \boldsymbol{E} ) \qquad \text{(653)}
```

the term which appears in the non-relativistic Schrödinger equation (100).

Now suppose that the electron possesses an additional magnetic moment $`\delta M`$ which does not arise from its charge. Such an additional moment is called “anomalous”. To give the electron an anomalous moment, we only need to add arbitrarily a term proportional to (653) to the Hamiltonian. Comparing (654) with (97) and (98), we see that (653) is a relativistic invariant and can be written

<a id="eq-654"></a>

```math
H_{M} = \tfrac{1}{2} iM \sum_{\mu} \sum_{\nu} \sigma_{\mu \nu} F_{\mu \nu} \qquad \text{(654)}
```

Hence an anomalous magnetic moment $`\delta M`$ will be given to the electron if the term

<a id="eq-655"></a>

```math
L_{M} = - \tfrac{1}{2} i\delta M \sum_{\mu} \sum_{\nu} \sigma_{\mu \nu} F_{\mu \nu} \qquad \text{(655)}
```

is added to the Lagrangian. This refers still to the one-electron Dirac equation. In the theory of the quantized Dirac field, the corresponding addition to the Lagrangian density (410) is

<a id="eq-656"></a>

```math
\mathscr{L}_{M} = - \tfrac{1}{2} i\delta M \overline{\psi} \sum_{\mu} \sum_{\nu} \sigma_{\mu \nu} \psi F_{\mu \nu}^{e} \qquad \text{(656)}
```

where it is supposed that the anomalous moment is interacting with the external Maxwell field. The addition (656) to the Lagrangian<sup><a id="fnref-85" href="#fn-85">85</a></sup> gives a relativistically invariant description of an anomalous moment.

Consider the effect of (656) on the scattering of an electron by the potentials (534). Treating the scattering in Born approximation and using (420), the contribution of (656) to the scattering matrix element is

<a id="eq-657"></a>

```math
U_{M} = \sum_{\mu ,\nu} \frac{\delta M}{2 \hbar c} \int \overline{\psi} ( x ) \sigma_{\mu \nu} \psi ( x ) F_{\mu \nu}^{e} ( x ) dx \qquad \text{(657)}
```

the integral being over all space-time. Using (542) for the initial and final electron wave-functions, and defining $`q , e`$ by (544) and (545), this matrix element becomes

<a id="eq-658"></a>

```math
U_{M} = i \frac{\delta M}{2 \hbar c} \sum_{\mu ,\nu} ( \overline{u}^{\prime} \sigma_{\mu \nu} u ) ( q_{\mu} e_{\nu} - q_{\nu} e_{\mu} ) = i \frac{\delta M}{2 \hbar c} \left[ \overline{u}^{\prime} ( {q\!\!\!/} {e\!\!\!/} - {e\!\!\!/} {q\!\!\!/} ) u \right] \qquad \text{(658)}
```

where we used $`\gamma_{k} \gamma_{\ell} = i\sigma_{m} ,k,\ell ,m = ( 1 , 2 , 3 )`$ cyclically permuted. Since we have also assumed (588) we may write simply

<a id="eq-659"></a>

```math
U_{M} = - i \frac{\delta M}{\hbar c} ( \overline{u}^{\prime} {e\!\!\!/} {q\!\!\!/} u ) \qquad \text{(659)}
```

<div align="right"><a href="book.pdf#page=128" target="_blank" title="This page in the PDF"><sup>[p. 122]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p123" href="book.pdf#page=129" target="_blank" title="This page in the PDF"><sup>[p. 123]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

Now comparing the matrix element (659) with (617), we see that the magnetic effect of the second-order radiative correction to scattering is exactly described by saying that the electron has an <a id="ix-104">anomalous magnetic moment</a> $`\delta M`$ given by

<a id="eq-660"></a>

```math
\delta M = - \frac{\alpha}{4 \pi} \frac{e \hbar}{mc} = + \frac{\alpha}{2 \pi} M \qquad \text{(660)}
```

This is the famous Schwinger correction to the electron magnetic moment, which we have now calculated. Not only for scattering but for all phenomena in the non-relativistic range, the magnetic part of the second-order radiative correction to the motion of an electron is equivalent simply to the anomalous magnetic moment (660).

This anomalous moment has been extremely accurately confirmed experimentally by<sup><a id="fnref-86" href="#fn-86">86</a></sup> Kusch, Prodell and Koenig (_Phys. Rev._ **83** (1951) 687) who find

```math
\frac{\delta M}{M} = 0 . 0 0 1 1 4 5 \pm 0 . 0 0 0 0 1 3
```

The calculated value including a fourth-order $`\alpha^{2}`$ correction found by Karplus and Kroll (_Phys. Rev._ **77** (1950) 536) is

```math
\frac{\delta M}{M} = \frac{\alpha}{2 \pi} - 2 . 9 7 3 \left( \frac{\alpha^{2}}{\pi^{2}} \right) = 0 . 0 0 1 1 4 5 4
```

## <a id="s-b-relativistic-calculation-of-the-lamb-shift"></a>B. Relativistic Calculation of the Lamb Shift

To make a correct relativistic calculation of the Lamb shift we have to repeat the treatment of line-shifts and line-widths which we gave earlier, only now using the relativistic theory for the atom. So we should set up the equation of motion of atom plus radiation field in the _Bound Interaction Representation_. The equation of motion is then given by (245), (247), only with the $`j_{\mu}`$ operator now describing the system of a relativistic atom. The solution of (245) can then be found as in the non-relativistic case, using the known wave-functions of the stationary states of the atom. In this way the Lamb shift was actually calculated by Lamb and Kroll<sup><a id="fnref-87" href="#fn-87">87</a></sup>, _Phys. Rev._ **75** (1949) 388. However, in their calculations Lamb and Kroll had troubles with the subtraction of the divergent mass-renormalization effect. Because the calculation was all in terms of the atomic wave-functions, it was not possible to keep using relativistically invariant notations all the way through. Hence the mass term could not be clearly separated from the remaining finite terms by its dependence on the particle momentum $`p`$, as it was separated for example in Eq. (566) during the calculation of radiative corrections to scattering. The final result of Lamb and Kroll was uncertain because of this difficulty in the mass separation. They obtained the correct answer 1052 Mc but only by making use of the experimentally _measured_ value $`\alpha / 2 \pi`$ of the electron anomalous magnetic moment.<sup><a id="fnref-88" href="#fn-88">88</a></sup>

Learning from the calculation of the radiative corrections to scattering, we see that to make a clear separation of the mass renormalization from observable effects, we must arrange the calculations so that the separation is done for a particle of momentum $`p`$ in a _variable_ Lorentz system. Then by varying the Lorentz system we can vary $`p`$ and identify the mass term unambiguously as the expression which has the correct dependence on $`p`$. To work in a variable Lorentz system, we must work in a representation which is independent of the Lorentz system, so that the calculations are formally invariant. The only convenient invariant representation is the _Free Interaction Representation_.

Hence our program is to set up the equation of motion first in the _Free Interaction Representation_, then carry through a relativistically invariant calculation to identify and cancel the divergent renormalization effects unambiguously. After this we must transform to the _Bound Interaction Representation_ for the final calculation of the line-shift. This two-stage calculation is absolutely necessary in order to get the right answers. It was Schwinger’s invention.

In the FIR the equation of motion is

<a id="eq-661"></a>

```math
i \hbar \frac{\partial \Psi}{\partial t} = \left( H^{e} ( t ) + H^{I} ( t ) \right) \Psi \qquad \text{(661)}
```

<div align="right"><a href="book.pdf#page=129" target="_blank" title="This page in the PDF"><sup>[p. 123]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p124" href="book.pdf#page=130" target="_blank" title="This page in the PDF"><sup>[p. 124]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

with $`H^{I}`$ given by (532) including the mass-renormalization term $`H_{S}`$. The first stage in the solution of (661) is to write

<a id="eq-662"></a>

```math
\Psi ( t ) = \Omega_{1} \Phi ( t ) \qquad \text{(662)}
```

where $`\Omega_{1} ( t )`$ is defined as in (492), only with $`e \overline{\psi} {A\!\!\!/} \psi`$ replaced by $`[ e \overline{\psi} {A\!\!\!/} \psi + i\delta mc^{2} \overline{\psi} \psi ]`$, and the function $`g_{A} ( t )`$ is as before supposed to tend to the limiting form $`g_{A} ( t ) \to 1`$ at the end of the calculation. The operator $`\Omega_{1} ( t )`$ satisfies

<a id="eq-663"></a>

```math
i \hbar \frac{\partial \Omega_{1} ( t )}{\partial t} = H^{I} ( t ) \Omega_{1} ( t ) \qquad \text{(663)}
```

for any value of $`t`$ not in the remote past, so that we may take $`g_{A} ( t ) = 1`$. Hence the <a id="ix-70">equation</a> of motion for $`\Phi ( t )`$ derived from (661) is just

<a id="eq-664"></a>

```math
i \hbar \frac{\partial \Phi}{\partial t} = H_{T} ( t ) \Phi \qquad \text{(664)}
```

<a id="eq-665"></a>

```math
H_{T} ( t ) = ( \Omega_{1} ( t ) )^{- 1} H^{e} ( t ) \Omega_{1} ( t ) \qquad \text{(665)}
```

The covariant part of the calculation, which is done in the FIR, is just the evaluation of this transformed <a id="ix-148">Hamiltonian</a> $`H_{T} ( t )`$.

### <a id="s-covariant-part-of-the-calculation"></a>Covariant Part of the Calculation

Let us write

<a id="eq-666"></a>

```math
H_{F} ( t ) = \Omega_{2} ( t ) H^{e} ( t ) \Omega_{1} ( t ) \qquad \text{(666)}
```

with $`\Omega_{2}`$ given by (490). Then

<a id="eq-667"></a>

```math
H_{T} ( t ) = ( \Omega_{2} ( t ) \Omega_{1} ( t ) )^{- 1} H_{F} ( t ) = S^{- 1} H_{F} ( t ) \qquad \text{(667)}
```

where $`S`$, given by (495), is the scattering matrix defined in the absence of the external potential $`A_{\mu}^{e}`$. We shall now restrict our attention to systems in which only one <a id="ix-114">electron</a> is actually present. We saw by Eq. (533) that $`S`$ applied to a one-electron state is equivalent to the unit operator, i. e.g. $`S`$ produces no real scattering or shift of phase in one-particle states. Therefore in discussing the hydrogen atom we may simply omit the $`S^{- 1}`$ in (667) and write

<a id="eq-668"></a>

```math
H_{T} ( t ) = H_{F} ( t ) \qquad \text{(668)}
```

Now $`H_{F} ( t )`$ is just the term involving $`H^{e} ( t )`$ in the series expansion (421). In fact we have, by direct multiplication of the series for $`\Omega_{1}`$ and $`\Omega_{2}`$,

<a id="eq-669"></a>

```math
H_{F} ( t ) = \sum_{n = 0}^{\infty} \left( \frac{- i}{\hbar} \right)^{n} \frac{1}{n !} \int \dots \int dt_{1} dt_{2} \dots dt_{n} P \left\{ H^{e} ( t ) ,H^{I} ( t_{1} ) ,\dots ,H^{I} ( t_{n} ) \right\} \qquad \text{(669)}
```

the damping functions $`g ( t_{i} )`$ being always understood when they are not written explicitly. Now (667) is directly related to the operator $`U`$ given by (535), namely

<a id="eq-670"></a>

```math
U = - \frac{i}{\hbar} \int_{-\infty}^{\infty} H_{F} ( t ) dt \qquad \text{(670)}
```

We write

<a id="eq-671"></a>

```math
H_{T} ( t ) = H^{e} ( t ) + H_{T 1} ( t ) + H_{T 2} ( t ) \qquad \text{(671)}
```

expanding $`H_{T}`$ in powers of the radiation interaction just as $`U`$ was expanded in (536)–(540). But the matrix elements of $`\left( U_{2} + U_{2}^{1} \right)`$ referring to one-electron transition have already been calculated and are given by (617) assuming non-relativistic velocities for the electron. This enables us to write down immediately a<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="book.pdf#page=130" target="_blank" title="This page in the PDF"><sup>[p. 124]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p125" href="book.pdf#page=131" target="_blank" title="This page in the PDF"><sup>[p. 125]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup></span> formula for the operator $`H_{T 2}`$, valid for one-<a id="ix-105">electron</a> transitions at non-relativistic velocities. In (617) each factor $`q_{\lambda}`$ may be replaced by $`( - i\partial /\partial x_{\lambda} )`$ operating on the potentials (534). Then (617) becomes

<a id="eq-672"></a>

```math
\begin{aligned} U_{2} + U_{2}^{\prime} &= \frac{1}{\mu^{2}} \frac{\alpha}{3 \pi} \left\{ \log \frac{\mu}{2 r} + \tfrac{1 1}{2 4} - \tfrac{1}{5} \right\} \left( \frac{e}{\hbar c} \right) \int \overline{\psi} ( \Box^{2} {A\!\!\!/} ) \psi ( x ) dx \\ & \quad + \frac{\alpha}{4 \pi} \frac{e}{mc^{2}} \int \overline{\psi} \sum_{\lambda} \frac{\partial {A\!\!\!/}}{\partial x_{\lambda}} \gamma_{\lambda} \psi ( x ) dx \end{aligned} \qquad \text{(672)}
```

And using (670) and (668) we deduce

<a id="eq-673"></a>

```math
\begin{aligned} H_{T 2} &= \frac{ie}{\mu^{2}} \frac{\alpha}{3 \pi} \left\{ \log \frac{\mu}{2 r} + \tfrac{1 1}{2 4} - \tfrac{1}{5} \right\} \int \overline{\psi} ( \Box^{2} {A\!\!\!/} ) \psi ( x ) d^{3} \boldsymbol{x} \\ & \quad + \frac{\alpha}{4 \pi} \frac{ie \hbar}{mc} \int \overline{\psi} \sum_{\lambda} \frac{\partial {A\!\!\!/}}{\partial x_{\lambda}} \gamma_{\lambda} \psi ( x ) d^{3} \boldsymbol{x} \end{aligned} \qquad \text{(673)}
```

Specializing now to the case of a time-independent electrostatic potential given by

<a id="eq-674"></a>

```math
A_{4} = i\varphi ( r ) , \quad V = - e\varphi , \qquad \text{(674)}
```

<a id="eq-675"></a>

```math
H^{e} ( t ) = \int V ( r ) ( \psi^{*} \psi ) d^{3} \boldsymbol{r} , \qquad \text{(675)}
```

we find<sup><a id="fnref-89" href="#fn-89">89</a></sup>

<a id="eq-676"></a>

```math
\begin{aligned} H_{T 2} &= \frac{\alpha}{3 \pi \mu^{2}} \left\{ \log \frac{\mu}{2 r} + \tfrac{1 1}{2 4} - \tfrac{1}{5} \right\} \int ( \nabla^{2} V ) ( \psi^{*} \psi ) d^{3} \boldsymbol{r} \\ & \quad - \frac{i\alpha}{4 \pi \mu} \int \psi^{*} \gamma_{4} ( \boldsymbol{\alpha} \boldsymbol{\cdot} \nabla V ) \psi d^{3} \boldsymbol{r} \end{aligned} \qquad \text{(676)}
```

The calculation of $`H_{T 2}`$, which is the main part of the <a id="ix-171">Lamb</a> shift calculation, can thus be taken over directly from the scattering calculation. In particular, the elimination of divergent <a id="ix-257">renormalization</a> effects does not have to be considered afresh. Once (676) has been derived, everything is finite and we are permitted to carry out the rest of the calculation in a non-covariant way. Note however that the low-energy photon frequency cut-off $`r`$ still appears in (676). We expect that this dependence on $`r`$ will finally disappear when the effects of $`H_{T 1}`$ are considered, the same cut-off being used in both $`H_{T 1}`$ and $`H_{T 2}`$.

We next turn to the evaluation of $`H_{T 1}`$, which is related to $`U_{1}`$ in the same way as $`H_{T 2}`$ to $`( U_{2} + U_{2}^{1} )`$. According to (484) the matrix element of $`U_{1}`$ for a one-electron transition between the states (542), with emission of the photon (440), is<sup><a id="fnref-90" href="#fn-90">90</a></sup>

<a id="eq-676a"></a>

```math
M_{1} = - \frac{e^{2}}{\hbar^{2} c^{2}} \overline{u}^{\prime} \left\{ {e\!\!\!/} \frac{1}{{p\!\!\!/} - {k\!\!\!/}^{\prime} - i\mu} {e\!\!\!/}^{\prime} + {e\!\!\!/}^{\prime} \frac{1}{{p\!\!\!/}^{\prime} + {k\!\!\!/}^{\prime} - i\mu} {e\!\!\!/} \right\} u \qquad \text{(676a)}
```

where now

<a id="eq-677"></a>

```math
e_{\mu} = e_{\mu} ( p^{\prime} + k^{\prime} - p ) \qquad \text{(677)}
```

is given by the Fourier expansion (534). Note that we cannot yet use the simple form (546) for $`M_{1}`$, because we do not know that $`k^{\prime} \ll p,q`$ for the photons which will be important in this problem. Using the Dirac equation satisfied by $`u`$ and $`u^{\prime}`$, we may write without approximations using (587) and rule 4 on page 87,

<a id="eq-677a"></a>

```math
M_{1} = - \frac{e^{2}}{2 \hbar^{2} c^{2}} \overline{u}^{\prime} \left\{ \frac{{e\!\!\!/} {k\!\!\!/}^{\prime} {e\!\!\!/}^{\prime} - 2 ( p \cdot e^{\prime} ) {e\!\!\!/}}{p \cdot k^{\prime}} + \frac{{e\!\!\!/}^{\prime} {k\!\!\!/}^{\prime} {e\!\!\!/} + 2 ( p^{\prime} \cdot e^{\prime} ) {e\!\!\!/}}{p^{\prime} \cdot k^{\prime}} \right\} u \qquad \text{(677a)}
```

Since $`p`$ and $`p^{\prime}`$ are assumed non-relativistic we may write

```math
p \cdot k^{\prime} = p^{\prime} \cdot k^{\prime} = - \mu k_{0}^{\prime}
```

<div align="right"><a href="book.pdf#page=131" target="_blank" title="This page in the PDF"><sup>[p. 125]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p126" href="book.pdf#page=132" target="_blank" title="This page in the PDF"><sup>[p. 126]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

and then

<a id="eq-678"></a>

```math
M_{1} = \frac{e^{2}}{2 \hbar^{2} c^{2} \mu k_{0}^{\prime}} \overline{u}^{\prime} \left\{ 2 ( ( p^{\prime} - p ) \cdot e^{\prime} ) {e\!\!\!/} + {e\!\!\!/}^{\prime} {k\!\!\!/}^{\prime} {e\!\!\!/} + {e\!\!\!/} {k\!\!\!/}^{\prime} {e\!\!\!/}^{\prime} \right\} u \qquad \text{(678)}
```

Now because we shall be considering only an electrostatic potential (674), $`{e\!\!\!/}`$ is a multiple of $`\gamma_{4}`$ simply. Then if $`k_{3}^{\prime}`$ is the space-like part of the vector $`k^{\prime}`$, we have

```math
{e\!\!\!/}^{\prime} {k\!\!\!/}_{3}^{\prime} {e\!\!\!/} + {e\!\!\!/} {k\!\!\!/}_{3}^{\prime} {e\!\!\!/}^{\prime} = {e\!\!\!/} \left\{ {e\!\!\!/}^{\prime} {k\!\!\!/}_{3}^{\prime} + {k\!\!\!/}_{3}^{\prime} {e\!\!\!/}^{\prime} \right\} = 0
```

Therefore

<a id="eq-679"></a>

```math
{e\!\!\!/}^{\prime} {k\!\!\!/}_{3}^{\prime} {e\!\!\!/} + {e\!\!\!/} {k\!\!\!/}_{3}^{\prime} {e\!\!\!/}^{\prime} = ik_{0}^{\prime} {e\!\!\!/}^{\prime} ( 2 \gamma_{4} {e\!\!\!/} ) \qquad \text{(679)}
```

Now this term (679) is small compared to the other term in (678), because $`{e\!\!\!/}^{\prime}`$ involves the matrices $`\gamma_{1} ,\gamma_{2} ,\gamma_{3}`$ while $`{e\!\!\!/}`$ involves $`\gamma_{4}`$, and the matrix elements of $`\gamma_{1} ,\gamma_{2} ,\gamma_{3}`$ for non-relativistic transitions are small, of the order of $`( v/c )`$. The term (679) in fact describes magnetic radiation, whereas the other term in (678) gives electric. The electric term gives an effect of the order of the <a id="ix-161">Lamb shift</a>. Hence in our approximation we may neglect the magnetic term and write

<a id="eq-680"></a>

```math
M_{1} = \frac{e^{2}}{\hbar^{2} c^{2} \mu k_{0}^{\prime}} ( ( p^{\prime} - p ) \cdot e^{\prime} ) ( \overline{u}^{\prime} {e\!\!\!/} u ) \qquad \text{(680)}
```

which is the same result as we should have obtained from (546).

Let $`Z_{A} ( x )`$ be the Hertzian vector corresponding to the radiation field potentials $`A_{\lambda} ( x )`$, defined by

<a id="eq-681"></a>

```math
A_{\lambda} ( x ) = \frac{d}{dt} Z_{\lambda} ( x ) \qquad \text{(681)}
```

Then the matrix element of $`Z_{\lambda} ( x )`$ for emitting the photon with potentials (440) is

<a id="eq-682"></a>

```math
Z_{\lambda} ( x ) = \frac{1}{ick_{0}^{\prime}} e_{\lambda}^{\prime} e^{- ik^{\prime} \cdot x} \qquad \text{(682)}
```

Compare with (422)<sup><a id="fnref-91" href="#fn-91">91</a></sup>.

Thus the operator $`U_{1}`$ which has the matrix element (680) may be written<sup><a id="fnref-92" href="#fn-92">92</a></sup>

<a id="eq-683"></a>

```math
U_{1} = \frac{e^{2}}{\hbar^{2} c\mu} \int dx \overline{\psi} ( Z \cdot \partial ) {A\!\!\!/}^{e} \psi ( x ) \qquad \text{(683)}
```

Using (670) and specializing by means of (674), this gives

<a id="eq-684"></a>

```math
H_{T 1} = \frac{e}{\hbar \mu} \int \psi^{*} ( Z \cdot \partial V ) \psi d^{3} \boldsymbol{r} \qquad \text{(684)}
```

This completes the evaluation of $`H_{T}`$.

### <a id="s-discussion-of-the-nature-of-the-phi-representation"></a>Discussion and the Nature of the $`\Phi`$-Representation

To understand the effect of the <a id="ix-149">transformation</a> (662), we observe that if $`\Psi ( t )`$ is the state of one real electron in the absence of an external field, then $`\Phi ( t )`$ will be independent of $`t`$ and will represent one “bare” electron with the same momentum as the real electron. In an actual hydrogen atom, we may consider the state $`\Psi ( t )`$ to a very good approximation as a superposition of states of a single real free electron; then $`\Phi ( t )`$ is a superposition of states of a single bare electron with the same distribution of momenta. Thus by the transformation from $`\Psi`$ to $`\Phi`$ we have eliminated the radiation field surrounding the electron, all remaining effects of this radiation field being contained in the operator $`H_{T}`$.

It is essential at this point to make sure that in the $`\Phi`$ representation the field-operators are still free-particle operators, with the correct equations of motion for operators in the FIR. Thus the transformation<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="book.pdf#page=132" target="_blank" title="This page in the PDF"><sup>[p. 126]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p127" href="book.pdf#page=133" target="_blank" title="This page in the PDF"><sup>[p. 127]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup></span> (662) is only a transformation from one set of variables to another within the FIR, and does not take us out of the FIR. This point was never explained properly by Schwinger in his papers, although he no doubt understood it himself.

Let then $`Q ( x )`$ be a field-operator of the $`\Psi`$ representation. Being a FIR operator, $`Q ( x )`$ satisfies

<a id="eq-685"></a>

```math
i \hbar \frac{dQ}{dt} = \boldsymbol{[} Q,H_{0} \boldsymbol{]} \qquad \text{(685)}
```

where $`H_{0}`$ is the Hamiltonian of the <a id="ix-87">Dirac</a> and Maxwell fields without interaction. In the $`\Phi`$ representation the corresponding field-operator is

<a id="eq-686"></a>

```math
Q^{\prime} ( x ) = ( \Omega_{1} ( t ) )^{- 1} Q ( x ) \Omega_{1} ( t ) \qquad \text{(686)}
```

Now $`\Omega_{1} ( t )`$ is given by (492) where we now take the limit $`g_{A} = 1`$. The operators appearing in (492) are all FIR operators satisfying equations of motion of the form (685). When the integrations in (492) are carried out, the integrated terms will still have the same time variation given by (685), except for those terms which correspond to transitions in which energy is conserved. The energy-conserving matrix elements will have an explicit linear dependence on $`t`$ after integration, which is not in accordance with (685). Therefore we conclude that the equation of motion

<a id="eq-687"></a>

```math
i \hbar \frac{d \Omega_{1}}{dt} = \boldsymbol{[} \Omega_{1} ,H_{0} \boldsymbol{]} \qquad \text{(687)}
```

is valid for all matrix elements of $`\Omega_{1}`$ which are not diagonal in the FIR. The same equation of motion is satisfied by $`( \Omega_{1} ( t ) )^{- 1}`$ with the same condition. Now we have seen that $`\Omega_{1} ( t )`$ has no matrix elements diagonal in $`H_{0}`$ which give transitions either from or into one-particle states. Hence (687) holds for all matrix elements in which either initial or final state is a one-particle state.

Combining (687) and the corresponding equation for $`( \Omega_{1} )^{- 1}`$ with (685) and (686), we have

<a id="eq-688"></a>

```math
i \hbar \frac{dQ^{\prime}}{dt} = \boldsymbol{[} Q^{\prime} ,H_{0} \boldsymbol{]} \qquad \text{(688)}
```

This equation (688) is valid for all matrix elements between one-particle states. Thus we can conclude that so long as we confine attention to a one-electron system, (688) is satisfied by all field operators of the $`\Phi`$ representation, and so the $`\Phi`$ representation is still within the FIR.

When we consider systems containing more than one particle, then $`\Omega_{1} ( t )`$ will have an explicit dependence on time in addition to (687). Then the $`\Phi`$ representation would no longer belong to the FIR. And this is physically reasonable, because in many-electron systems it is not in general possible to transform away the radiation interaction completely, the radiation interaction by itself giving rise to real effects such as Møller scattering which we should not wish to transform away.

### <a id="s-concluding-non-covariant-part-of-the-calculation"></a>Concluding Non-Covariant Part of the Calculation

Having established that the $`\Phi`$-representation in which (664) holds is the FIR, we now proceed at once to transform to the BIR in which we shall finish the calculation of the <a id="ix-172">Lamb shift</a>. To transform to the BIR, we write

<a id="eq-689"></a>

```math
\Phi ( t ) = e^{iH_{0} t/ \hbar} e^{- i \{ H_{0} + H^{e} \} t/ \hbar} \Phi^{\prime} ( t ) \qquad \text{(689)}
```

The new wave-function $`\Phi^{\prime} ( t )`$ thus satisfies

<a id="eq-690"></a>

```math
i \hbar \frac{\partial \Phi^{\prime}}{\partial t} = \{ H_{T 1} ( t ) + H_{T 2} ( t ) \} \Phi^{\prime} \qquad \text{(690)}
```

where $`H_{T 1}`$ and $`H_{T 2}`$ are given by (684) and (676), only now the $`\psi^{*}`$ and $`\psi`$ operators have the time-variation of the Dirac field in the external potential $`V`$.

<div align="right"><a href="book.pdf#page=133" target="_blank" title="This page in the PDF"><sup>[p. 127]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p128" href="book.pdf#page=134" target="_blank" title="This page in the PDF"><sup>[p. 128]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

To solve (690) we may now use precisely the method that we used for solving (245) in the non-relativistic treatment. There are only two differences, (i) we have now the extra term $`H_{T 2}`$, and (ii) the form of $`H_{T 1}`$ is different form (247).

Since we are working only to second order in the radiation interaction and $`H_{T 2}`$ is already of that order, $`H_{T 2}`$ is to be treated only as a first-order perturbation. Then $`H_{T 2}`$ will have no effect on the line-width $`\Gamma`$, and will contribute to the line-shift $`\Delta E`$ just the expectation-value of (676) in the state $`\psi_{0}`$ of the atom, namely

<a id="eq-691"></a>

```math
\Delta E_{2} = \frac{\alpha}{3 \pi \mu^{2}} \left\{ \log \frac{\mu}{2 r} + \tfrac{1 1}{2 4} - \tfrac{1}{5} \right\} \int ( \nabla^{2} V ) | \psi_{0} |^{2} d^{3} \boldsymbol{r} - \frac{i\alpha}{4 \pi \mu} \int \psi_{0}^{*} \gamma_{4} ( \boldsymbol{\alpha} \cdot \nabla V ) \psi_{0} d^{3} \boldsymbol{r} \qquad \text{(691)}
```

The effect of the change from (247) to (684) is that the matrix element $`j_{\mu}^{k} ( nm )`$ given by (256) now becomes everywhere replaced by

<a id="eq-692"></a>

```math
J_{\mu}^{k} ( nm ) = \frac{ie}{\hbar \mu | \boldsymbol{k} |} \int \psi_{n}^{*} \frac{\partial V}{\partial x_{\mu}} e^{- i \boldsymbol{k} \cdot \boldsymbol{r}} \psi_{m} d^{3} \boldsymbol{r} \qquad \text{(692)}
```

We see this by comparing (247) and (684), noting that

```math
\boldsymbol{j} ( r,t ) \leftrightarrow \frac{ec}{\hbar \mu} \psi^{*} \psi \nabla V \int dt
```

or

```math
\int \boldsymbol{j}^{S} ( r ) e^{- i \boldsymbol{k} \cdot \boldsymbol{r}} d^{3} \boldsymbol{r} \leftrightarrow \frac{iec}{\hbar \mu | \boldsymbol{k} | c} \int \psi^{*} \psi \nabla Ve^{- i \boldsymbol{k} \cdot \boldsymbol{r}} d^{3} \boldsymbol{r}
```

In the previous calculation we used a non-relativistic dipole approximation for $`j_{\mu}`$ which gave according to (272)

<a id="eq-693"></a>

```math
j_{\mu}^{k} ( nm ) = + \frac{ie \hbar}{m} \int \psi_{n}^{*} \frac{\partial \psi}{\partial x_{\mu}} d^{3} \boldsymbol{r} \qquad \text{(693)}
```

We shall again use a dipole approximation and drop the exponential factor in (692). Then taking for the atom the non-relativistic Hamiltonian

<a id="eq-694"></a>

```math
H = \frac{p^{2}}{2 m} + V \qquad \text{(694)}
```

the difference between (692) and (693) becomes

<a id="eq-695"></a>

```math
J_{\mu}^{k} ( nm ) - j_{\mu}^{k} ( nm ) = \frac{ie}{\hbar \mu | \boldsymbol{k} |} \left\{ \int \psi_{n}^{*} \frac{\partial \psi}{\partial x_{\mu}} d^{3} \boldsymbol{r} \right\} ( E_{m} - E_{n} - hc | \boldsymbol{k} | ) \qquad \text{(695)}
```

where we used $`\boldsymbol{[} p^{2} ,p_{\mu} \boldsymbol{]} = 0`$ and $`\int p_{\mu} \psi_{n}^{*} p^{2} \psi_{m} d^{3} \boldsymbol{r} = - \int \psi_{n}^{*} p_{\mu} p^{2} \psi_{m} d^{3} \boldsymbol{r}`$. This difference vanishes for transitions in which energy is conserved. Hence the value of $`\Gamma`$ given by (262) is unaffected by the change from $`j`$ to $`J`$. The value $`\Gamma`$ calculated previously is still valid in the relativistic theory, except for very small effects from magnetic radiation which we have neglected.

Using (695) we have the simple relation between $`j_{\mu}`$ and $`J_{\mu}`$,

<a id="eq-696"></a>

```math
J_{\mu}^{k} ( nm ) = j_{\mu}^{k} ( nm ) \frac{E_{m} - E_{n}}{hc | \boldsymbol{k} |} \qquad \text{(696)}
```

Using formula (261) with $`J`$ substituted for $`j`$, the contribution from $`H_{T 1}`$ to the line-shift becomes instead of (273)

<a id="eq-697"></a>

```math
\Delta E_{1} = - \frac{e^{2}}{6 \pi^{2} m^{2} \hbar c^{3}} \int_{r}^{\infty} \frac{dk}{k} \sum_{n} \frac{( E_{n} - E_{0} )^{2} | p_{n 0} |^{2}}{E_{n} - E_{0} + hc | \boldsymbol{k} |} \qquad \text{(697)}
```

The integral is now convergent at high frequencies and only divergent at low frequencies where the cut-off $`r`$ is now required to make it finite. The shift (697) would be zero for a free particle, and so there is no question of subtracting away a mass-renormalization term as we did from (273); in the relativistic treatment the mass-subtraction was already done long before this stage of the calculation was reached.

<div align="right"><a href="book.pdf#page=134" target="_blank" title="This page in the PDF"><sup>[p. 128]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p129" href="book.pdf#page=135" target="_blank" title="This page in the PDF"><sup>[p. 129]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

Integrating (697) directly over $`k`$, and taking $`r`$ to be small compared with $`( E_{n} - E_{0} )`$, we find

<a id="eq-698"></a>

```math
\Delta E_{1} = - \frac{e^{2}}{6 \pi^{2} m^{2} \hbar c^{3}} \sum_{n} ( E_{n} - E_{0} )^{2} | p_{n 0} |^{2} \log \frac{| E_{n} - E_{0} |}{hcr} \qquad \text{(698)}
```

This is precisely the non-relativistic line-shift (278) with $`r`$ substituted for $`K`$. Defining $`( E - E_{0} )_{\text{ av }}`$ by (279) and using (281), we have

<a id="eq-699"></a>

```math
\Delta E_{1} = \frac{\alpha}{3 \pi \mu^{2}} \left\{ \log \frac{hcr}{( E - E_{0} )_{\text{ av }}} \right\} \int ( \nabla^{2} V ) | \psi_{0} |^{2} d^{3} \boldsymbol{r} \qquad \text{(699)}
```

This combines with (691) to give for the total level shift

<a id="eq-700"></a>

```math
\Delta E = \frac{\alpha}{3 \pi \mu^{2}} \left\{ \log \frac{mc^{2}}{2 ( E - E_{0} )_{\text{ av }}} + \tfrac{1 1}{2 4} - \tfrac{1}{5} \right\} \int ( \nabla^{2} V ) | \psi_{0} |^{2} d^{3} \boldsymbol{r} - \frac{i\alpha}{4 \pi \mu} \int \psi_{0}^{*} \gamma_{4} ( \boldsymbol{\alpha} \boldsymbol{\cdot} \nabla V ) \psi_{0} d^{3} \boldsymbol{r} \qquad \text{(700)}
```

a result which is completely divergence-free and independent of $`r`$.

The second term of (700) represents the effect of the anomalous magnetic moment of the <a id="ix-108">electron</a> on the energy levels. It therefore gives a spin-dependent shift which modifies slightly the fine-structure which arises from the <a id="ix-78">Dirac</a> magnetic moment. To evaluate this term we use the Dirac equations (see (38)).

<a id="eq-701"></a>

```math
mc^{2} \gamma_{4} \psi_{0} = ( E_{0} - V ) \psi_{0} + i \hbar c ( \boldsymbol{\alpha} \boldsymbol{\cdot} \nabla ) \psi_{0} \qquad \text{(701)}
```

<a id="eq-702"></a>

```math
mc^{2} \psi_{0}^{*} \gamma_{4} = \psi_{0}^{*} ( E_{0} - V ) - i \hbar c ( \nabla \psi_{0}^{*} \boldsymbol{\cdot} \boldsymbol{\alpha} ) \qquad \text{(702)}
```

Using both (701) and (702) in turn in the second term of (700) and adding the results using $`\alpha^{i} \gamma_{4} + \gamma_{4} \alpha^{i} = 0`$ the terms in $`( E_{0} - V )`$ cancel and we find<sup><a id="fnref-93" href="#fn-93">93</a></sup>

<a id="eq-703"></a>

```math
\begin{aligned} & \quad 2 mc^{2} \int \psi_{0}^{*} \gamma_{4} ( \boldsymbol{\alpha} \boldsymbol{\cdot} \nabla V ) \psi_{0} d^{3} \boldsymbol{r} \\ &= - i \hbar c \int \{ ( \nabla \psi_{0}^{*} \boldsymbol{\cdot} \boldsymbol{\alpha} ) ( \boldsymbol{\alpha} \boldsymbol{\cdot} \nabla V ) \psi_{0} + \psi_{0}^{*} ( \boldsymbol{\alpha} \boldsymbol{\cdot} \nabla V ) ( \boldsymbol{\alpha} \boldsymbol{\cdot} \nabla \psi_{0} ) \} d^{3} \boldsymbol{r} \\ &= - i \hbar c \int \{ ( \nabla \psi_{0}^{*} \boldsymbol{\cdot} \boldsymbol{\sigma} ) ( \boldsymbol{\sigma} \boldsymbol{\cdot} \nabla V ) \psi_{0} + \psi_{0}^{*} ( \boldsymbol{\sigma} \boldsymbol{\cdot} \nabla V ) ( \boldsymbol{\sigma} \boldsymbol{\cdot} \nabla \psi_{0} ) \} d^{3} \boldsymbol{r} \\ &= - i \hbar c \int \{ \psi_{0} [ \nabla \psi_{0}^{*} \boldsymbol{\cdot} \nabla V + i \boldsymbol{\sigma} \boldsymbol{\cdot} ( \nabla \psi_{0}^{*} \times \nabla V ) ] + \psi_{0}^{*} [ \nabla \psi_{0} \boldsymbol{\cdot} \nabla V + i \boldsymbol{\sigma} \boldsymbol{\cdot} ( \nabla \psi_{0} \times \nabla V ) ] \} d^{3} \boldsymbol{r} \\ &= i \hbar c \int \left\{ + ( \nabla^{2} V ) \psi_{0}^{*} \psi_{0} - 2 i\psi^{*} [ \boldsymbol{\sigma} \boldsymbol{\cdot} ( \nabla V \times \nabla ) ] \psi_{0} \right\} d^{3} \boldsymbol{r} \end{aligned} \qquad \text{(703)}
```

Here we used $`\alpha^{i} = \epsilon \sigma_{i}`$ (see p. 20), $`\epsilon^{2} = \mathbb{I}`$, and the formula

```math
( \boldsymbol{\sigma} \cdot \boldsymbol{B} ) ( \boldsymbol{\sigma} \cdot \boldsymbol{C} ) = ( \boldsymbol{B} \cdot \boldsymbol{C} ) + i ( \boldsymbol{\sigma} \cdot \boldsymbol{B} \times \boldsymbol{C} )
```

See Dirac, _The Principles of Quantum Mechanics_, third edition, p. 263.

Now suppose $`V`$ is a central potential, a function of $`r`$ only. Then

<a id="eq-704"></a>

```math
\nabla V \times \nabla = \frac{1}{r} \frac{dV}{dr} ( \boldsymbol{r} \times \nabla ) = \frac{1}{r} \frac{dV}{dr} \left( \frac{i}{\hbar} \boldsymbol{L} \right) \qquad \text{(704)}
```

with $`\boldsymbol{L}`$, the orbital angular momentum, is given by (39). In this case (700) becomes

<a id="eq-705"></a>

```math
\begin{aligned} \Delta E &= \frac{\alpha}{3 \pi \mu^{2}} \left\{ \log \frac{mc^{2}}{2 ( E - E_{0} )_{\text{ avg }}} + \tfrac{5}{6} - \tfrac{1}{5} \right\} \int ( \nabla^{2} V ) | \psi_{0} |^{2} d^{3} \boldsymbol{r} \\ & \quad + \frac{\alpha}{4 \pi \mu^{2} \hbar} \int \psi_{0}^{*} \left( \frac{1}{r} \frac{dV}{dr} \right) ( \boldsymbol{\sigma} \cdot \boldsymbol{L} ) \psi_{0} d^{3} \boldsymbol{r} \end{aligned} \qquad \text{(705)}
```

<div align="right"><a href="book.pdf#page=135" target="_blank" title="This page in the PDF"><sup>[p. 129]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p130" href="book.pdf#page=136" target="_blank" title="This page in the PDF"><sup>[p. 130]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

In the non-relativistic theory of the hydrogen atom, the quantum number $`j`$ given by (72) is related to the operator $`( \boldsymbol{\sigma} \cdot \boldsymbol{L} )`$ by

<a id="eq-706"></a>

```math
\frac{1}{\hbar} ( \boldsymbol{\sigma} \cdot \boldsymbol{L} ) = \begin{cases} \ell , & j = \ell + \tfrac{1}{2} \\ - \ell - 1 , & j = \ell - \tfrac{1}{2} \end{cases} \qquad \text{(706)}
```

Therefore for the hydrogen atom

<a id="eq-707"></a>

```math
\Delta E = \frac{\alpha e^{2}}{3 \pi \mu^{2}} \left\{ \log \frac{mc^{2}}{2 ( E - E_{0} )_{\text{ avg }}} + \tfrac{5}{6} - \tfrac{1}{5} \right\} | \psi_{0} ( 0 ) |^{2} + \frac{\alpha e^{2}}{1 6 \pi^{2} \mu^{2}} q \int \frac{1}{r^{3}} | \psi_{0} |^{2} d^{3} \boldsymbol{r} \qquad \text{(707)}
```

where $`q`$ is the coefficient (706).

For $`s`$-states we have $`q = 0`$ and so the shift reduces to (see (284))

<a id="eq-708"></a>

```math
\Delta E = \frac{8 \alpha^{3}}{3 \pi} \frac{1}{n^{3}} \text{ Ry } \left\{ \log \frac{mc^{2}}{2 ( E - E_{0} )_{\text{ avg }}} + \tfrac{5}{6} - \tfrac{1}{5} \right\} \qquad \text{(708)}
```

for the state with principal quantum number $`n`$. For all other states the term in $`| \psi_{0} ( 0 ) |^{2}`$ is zero, and the shift depends only on the integral

<a id="eq-709"></a>

```math
\left( \frac{1}{r^{3}} \right) = \int \frac{1}{r^{3}} | \psi_{0} |^{2} d^{3} \boldsymbol{r} \qquad \text{(709)}
```

The value of (709) is given by Bethe, _Handbuch der Physik_, Vol. 24/1, p. 286, Eq. (3.26) <a id="refback-20-1"></a>[[20]](#ref-20). It is

<a id="eq-710"></a>

```math
\left( \frac{1}{r^{3}} \right) = \frac{1}{\ell ( \ell + \tfrac{1}{2} ) ( \ell + 1 ) n^{3} a_{o}^{3}} \qquad \text{(710)}
```

where $`a_{o}`$ is the Bohr radius of the hydrogen atom. Hence the shift for states with $`\ell \neq 0`$ becomes

<a id="eq-711"></a>

```math
\Delta E = \frac{\alpha^{3}}{2 \pi} \frac{1}{n^{3}} \text{ Ry } \frac{1}{( \ell + \tfrac{1}{2} ) ( \ell + 1 )} \quad \text{ for } j = \ell + \tfrac{1}{2} \qquad \text{(711)}
```

<a id="eq-712"></a>

```math
\Delta E = - \frac{\alpha^{3}}{2 \pi} \frac{1}{n^{3}} \text{ Ry } \frac{1}{\ell ( \ell + \tfrac{1}{2} )} \quad \text{ for } j = \ell - \tfrac{1}{2} \qquad \text{(712)}
```

For the relative displacement of the 2$`s`$ and 2$`p_{1 / 2}`$ levels, which in the <a id="ix-80">Dirac</a> theory were degenerate, we have finally by subtracting (712) from (708)

<a id="eq-713"></a>

```math
\Delta E = \frac{\alpha^{3}}{3 \pi} \text{ Ry } \left\{ \log \frac{mc^{2}}{2 ( E - E_{0} )_{\text{ avg }}} + \tfrac{5}{6} - \tfrac{1}{5} + \tfrac{1}{8} \right\} = 1 0 5 1 \text{ Megacycles } \qquad \text{(713)}
```

### <a id="s-accuracy-of-the-lamb-shift-calculation"></a>Accuracy of the Lamb Shift Calculation

With the relativistic calculation of the Lamb shift which we have done, this course comes to an end. In this calculation we have met and seen how to overcome all the problems of mass and charge renormalization. We can say we now have a workable quantum electrodynamics which will give finite and unambiguous values for all observable quantities.

This calculation of the Lamb shift was of course not exact. The two most important errors were<br>
(i) using non-relativistic wave-functions and the dipole radiation approximation in evaluating the effects of $`H_{T 1}`$;

(ii) neglecting the finite mass of the proton.

To correct these errors, very long calculations have been done. In connection with (i), Baranger <a id="refback-21-1"></a>[[21]](#ref-21) has calculated the effect of using relativistic theory in the treatment of $`H_{T 1}`$ and he finds the observed shift increases by 7 megacycles. The effects of (ii) are being looked at by Salpeter <a id="refback-22-1"></a>[[22]](#ref-22) but are not greater than 1 - 2 megacycles at most. In addition we have not considered

<div align="right"><a href="book.pdf#page=136" target="_blank" title="This page in the PDF"><sup>[p. 130]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p131" href="book.pdf#page=137" target="_blank" title="This page in the PDF"><sup>[p. 131]</sup></a> <sup>SCATTERING BY A STATIC POTENTIAL</sup>

(iii) effects of fourth order in the radiation interaction. These are being looked at by Kroll and others

<a id="refback-23-1"></a>[[23]](#ref-23); they are certainly less than 1 megacycle. <a id="refback-24-1"></a>[[24]](#ref-24)

Therefore the theoretical value of the Lamb shift now stands at $`1058 \pm 2`$ megacycles. There is no clear discrepancy between this and the experimental value $`1062 \pm 5`$ though a discrepancy may be found when the experiments and the theory are further cleaned up.

<div align="center">

The End

</div>

---

## Notes

<a id="fn-82"></a>**82.** In the first line, twice in the fourth line, and in the first appearance in the sixth line, the expression $`| u^{\prime *} u |`$ lacked the exponent 2. These have been supplied. [↩](#fnref-82)

<a id="fn-83"></a>**83.** The modulus bars around $`p`$ were absent. [↩](#fnref-83)

<a id="fn-84"></a>**84.** “slowly-varying” replaces “slowly-carrying” [↩](#fnref-84)

<a id="fn-85"></a>**85.** For “Lagrangian” read here “Lagrangian density”. Field theorists, by an abuse of language, often say the first and mean the second. [↩](#fnref-85)

<a id="fn-86"></a>**86.** The original citation lacked Prodell’s name. [↩](#fnref-86)

<a id="fn-87"></a>**87.** In Schwinger’s anthology. [↩](#fnref-87)

<a id="fn-88"></a>**88.** The notation “Mc” is outmoded; usually this is written “MHz.” [↩](#fnref-88)

<a id="fn-89"></a>**89.** “$`\alpha`$” is the fine-structure constant, $`\frac{1}{1 3 7 . 0 3 6}`$; “$`\boldsymbol{\alpha}`$” is the Dirac matrix. Originally “$`\boldsymbol{\alpha} \boldsymbol{\cdot} \nabla`$” was rendered as “$`\alpha \cdot`$ grad”. [↩](#fnref-89)

<a id="fn-90"></a>**90.** The equation labeling was faulty. In the second edition, what is here labeled (676a) was a _second_ (676), and what is here labeled (677a) had no label at all. It might have been all right to leave Eq. (677a) unlabeled, except that in the first edition, _both_ Eq. (677) _and_ Eq. (677a) are labeled (677)! This is a compromise. [↩](#fnref-90)

<a id="fn-91"></a>**91.** The comparison with Eq. (422) is not obvious. Perhaps Eq. (438) was meant? [↩](#fnref-91)

<a id="fn-92"></a>**92.** The integrand was originally written [↩](#fnref-92)

```math
\overline{\psi} ( Z \boldsymbol{\cdot} \text{ grad } ) {A\!\!\!/}^{e} \psi ( x )
```

Since $`Z_{\lambda}`$ is a Lorentz vector, the gradient must likewise be. So “grad” here must be $`\partial_{\lambda}`$, not $`\nabla`$. One goes from (682) to (680) by an integration by parts; since there are in (680) apparently the dot product of two 4-vectors, this supports the identification here of grad = $`\partial_{\lambda}`$.

<a id="fn-93"></a>**93.** In the second to last line, the term $`i \boldsymbol{\sigma} \boldsymbol{\cdot} ( \nabla \psi_{0} \times \nabla V )`$ was written with a dot product between the two gradients, rather than a cross product. [↩](#fnref-93)

---

## References

<a id="ref-20"></a>**[20]** Hans A. Bethe & Edwin E. Salpeter, _Quantum Mechanics of One- and Two-Electron Atoms_, Springer-Verlag, Berlin, 1957. Reissued by Plenum Publishing Co., New York, 1977, (paperback edition). This is a revised and updated version of the article Dyson cites, H. A. Bethe, “Quantenmechanik der Einund Zwei-Elektronenprobleme”, _Handbuch der Physik_, Bd. 24/1, Springer, Berlin, 1933. The relevant formula for Eq. (710) is to be found in the new work with exactly the same label, (3.26), on p. 17. Note that Bethe & Salpeter use Hartree’s “atomic units”, so that distances are measured in terms of $`a_{o}`$. [↩](#refback-20-1)

<a id="ref-21"></a>**[21]** M. Baranger, H. A. Bethe & R. P. Feynman, “Relativistic Corrections to the Lamb Shift”, _Phys. Rev._ **92** (1953) 482. [↩](#refback-21-1)

<a id="ref-22"></a>**[22]** E. E. Salpeter, “Mass Corrections to the Fine Structure of Hydrogen-Like Atoms”, _Phys. Rev._ **87** (1952) 328. [↩](#refback-22-1)

<a id="ref-23"></a>**[23]** M. Baranger, F. J. Dyson & E. E. Salpeter, “Fourth-Order Vacuum Polarization”, _Phys. Rev._ **88** (1952) 680. [↩](#refback-23-1)

<a id="ref-24"></a>**[24]** E. E. Salpeter, “The Lamb Shift for Hydrogen and Deuterium”, _Phys. Rev._ **89** (1953) 93. [↩](#refback-24-1)

---

[← General Theory of Free Particle Scattering](07-general-theory-of-free-particle-scattering.md) · [Typist’s Afterword →](09-typist-s-afterword.md)
