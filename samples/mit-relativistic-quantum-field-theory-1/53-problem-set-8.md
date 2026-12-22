[← Problem Set 7 Solutions](52-problem-set-7-solutions.md) · [Contents](00-contents.md) · [Problem Set 8 Solutions →](54-problem-set-8-solutions.md)

---

# Problem Set 8

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-8"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset08.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 8

Apr. 4, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 3

<a id="notes"></a>**Notes: conventions and some useful formulae**

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>Conventions of $`\gamma`$ matrices:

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

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>The Dirac equation has the form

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

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>A spinor $`\psi`$ transforms under a Lorentz transformation $`\Lambda`$ as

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
(\mathcal{J}^{\lambda\rho})^{\mu}_{\ \nu} = i \left( \eta^{\lambda\mu} \delta^{\rho}_{\ \nu} - \eta^{\rho\mu} \delta^{\lambda}_{\ \nu} \right), \qquad \Sigma^{\lambda\rho} = \frac{i}{4} [\gamma^{\lambda}, \gamma^{\rho}] \ . \qquad \text{(7)}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">4. </span>Note the relations

<a id="eq-8"></a>

```math
[ \Sigma^{\lambda \rho} ,\gamma^{\mu} ] = - \left( \mathcal{J}^{\lambda \rho} \right)^{\mu}{}_{\nu} \gamma^{\nu} , \qquad \text{(8)}
```

<a id="eq-9"></a>

```math
S ( \Lambda ) \gamma^{\mu} S^{- 1} ( \Lambda ) = ( \Lambda^{- 1} )^{\mu}{}_{\nu} \gamma^{\nu} , \qquad \text{(9)}
```

<a id="eq-10"></a>

```math
S^{\dagger} = - \gamma^{0} S^{- 1} \gamma^{0} \qquad \text{(10)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset08.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset08.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">5. </span>$`u_{s} ( \vec{k} ) e^{ik \cdot x}`$ and $`v_{s} ( \vec{k} ) e^{- ik \cdot x} , s = 1 ,`$ 2 denote respectively a basis of positive and negative energy solutions to the Dirac equation, with $`k^{2} = - m^{2}`$.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">6. </span>We normalize $`u_{s} ( \vec{k} )`$ and $`v_{s} ( \vec{k} )`$ as

<a id="eq-11"></a>

```math
\bar{u}_{r} ( \vec{k} ) u_{s} ( \vec{k} ) = 2 mi\delta_{rs} , \quad \bar{v}_{r} ( \vec{k} ) v_{s} ( \vec{k} ) = - 2 mi\delta_{rs} . \qquad \text{(11)}
```

$`u_{s} ( \vec{k} )`$ and $`v_{s} ( \vec{k} )`$ are orthogonal

<a id="eq-12"></a>

```math
\bar{u}_{r} ( \vec{k} ) v_{s} ( \vec{k} ) = 0 , \quad \bar{v}_{r} ( \vec{k} ) u_{s} ( \vec{k} ) = 0 . \qquad \text{(12)}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">7. </span>With normalization (11), we have

<a id="eq-13"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) u_{s} ( \vec{k} ) = 2 E\delta_{rs} , \quad v_{r}^{\dagger} ( \vec{k} ) v_{s} ( \vec{k} ) = 2 E\delta_{rs} , \qquad \text{(13)}
```

and the orthogonal relations (12) can also be written as

<a id="eq-14"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) v_{s} ( - \vec{k} ) = 0 , \quad v_{r}^{\dagger} ( \vec{k} ) u_{s} ( - \vec{k} ) = 0 . \qquad \text{(14)}
```

These relations are valid for any choices of basis and any representation of gamma matrices once the normalizations are fixed as in (11).

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">8. </span>With normalization (11), one can also show that

<a id="eq-15"></a>

```math
\Lambda_{+} ( \vec{k} ) = \sum_{s = 1 , 2} u_{s} ( \vec{k} ) \otimes \bar{u}_{s} ( \vec{k} ) = i ( i {k\!\!\!/} + m ) , \qquad \text{(15)}
```

<a id="eq-16"></a>

```math
\Lambda_{-} ( \vec{k} ) = \sum_{s = 1 , 2} v_{s} ( \vec{k} ) \otimes \bar{v}_{s} ( \vec{k} ) = - i ( - i {k\!\!\!/} + m ) . \qquad \text{(16)}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">9. </span>An operator solution $`\psi ( x )`$ to the Dirac equation can be expanded as

<a id="eq-17"></a>

```math
\psi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left[ a_{\vec{k}}^{( s )} u_{s} ( \vec{k} ) e^{ik \cdot x} + \left( c_{\vec{k}}^{( s )} \right)^{\dagger} v_{s} ( \vec{k} ) e^{- ik \cdot x} \right] . \qquad \text{(17)}
```

where the operators $`a_{\vec{k}}^{( s )} , ( a_{\vec{k}}^{( s )} )^{\dagger}`$ and $`c_{\vec{k}}^{( s )} , ( c_{\vec{k}}^{( s )} )^{\dagger}`$ satisfy the relations

<a id="eq-18"></a>

```math
\{ a_{\vec{k}}^{( r )} , ( a_{\vec{k}^{\prime}}^{( s )} )^{\dagger} \} = \{ c_{\vec{k}}^{( r )} , ( c_{\vec{k}^{\prime}}^{( s )} )^{\dagger} \} = \delta_{rs} ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}^{\prime} ) , \qquad \text{(18)}
```

<a id="eq-19"></a>

```math
\{ a_{\vec{k}}^{( r )} ,a_{\vec{k}^{\prime}}^{( s )} \} = \{ c_{\vec{k}}^{( r )} ,c_{\vec{k}^{\prime}}^{( s )} \} = 0 . \qquad \text{(19)}
```

</div>

<a id="problem-set-8"></a>**Problem Set 8**<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_pset08.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p3" href="pdf/mit8_323_s23_pset08.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></span> 1. **Some proofs (21 points)**

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>From the definitions of (6), prove (9).

_Hint: use_ (8)_._

<a id="note"></a>_Note: in lecture we derived the infinitesimal version of_ (9)_. Here you need to prove the finite version._

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Prove (10).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>From Lorentz transformation of $`\psi`$, show that $`\bar{\psi} \psi`$ and $`\bar{\psi} \gamma^{\mu} \psi`$ transform under respectively as a scalar and a vector.

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>**Some identities (8 points)**<br>
Without using any explicit form of $`u_{s}`$ and $`v_{s}`$, show: one of the relations in (13). In other words, show one of the following

<a id="eq-20"></a>

```math
u_{r}^{\dagger} ( \vec{k} ) u_{s} ( \vec{k} ) = - \frac{iE}{m} \bar{u}^{r} ( \vec{k} ) u_{s} ( \vec{k} ) , \quad v_{r}^{\dagger} ( \vec{k} ) v_{s} ( \vec{k} ) = \frac{iE}{m} \bar{v}^{r} ( \vec{k} ) v_{s} ( \vec{k} ) . \qquad \text{(20)}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>**Stress tensor and the Hamiltonian for the Dirac theory (21 points)**

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>The Dirac action is translationally invariant. Use the Noether procedure to construct the corresponding conserved currents $`\Theta^{\mu \nu}`$, i.e. the energy-momentum tensor.

The “charge” density $`\Theta`$<sup>00</sup> for time translation is the energy density. Show that your $`\Theta`$<sup>00</sup> indeed coincides with the Hamiltonian density $`\mathcal{H}`$ we derived in lecture, i.e.

<a id="eq-21"></a>

```math
\Theta^{0 0} = \mathcal{H} = i \bar{\psi} ( \gamma^{i} \partial_{i} - m ) \psi . \qquad \text{(21)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that using the Dirac equations the Hamiltonian can be written as

<a id="eq-22"></a>

```math
H = i \int d^{3} x\psi^{\dagger} \partial_{t} \psi \qquad \text{(22)}
```

and express $`H`$ in terms of $`a_{\vec{k}}^{( s )} , ( a_{\vec{k}}^{( s )} )^{\dagger}`$ and $`c_{\vec{k}}^{( s )} , ( c_{\vec{k}}^{( s )} )^{\dagger}`$ introduced in (17).

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>What is the vacuum energy density? (You can leave the answer as an integral). Discuss the differences with that for a scalar.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">4. </span>**Angular momentum operators (30 points)**<br>
The Dirac action (4) is Lorentz invariant.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Write down an infinitesimal Lorentz transformation for $`\psi`$.

<div align="right"><a href="pdf/mit8_323_s23_pset08.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset08.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Use the Noether procedure to construct the conserved _charges_ $`M^{\mu \nu}`$ associated with Lorentz transformations, and show that $`M^{\mu \nu}`$ can be written as a sum of a “spin” part $`S^{\mu \nu}`$ and an “orbital angular momentum” part $`L^{\mu \nu}`$, i.e.

<a id="eq-23"></a>

```math
M^{\mu \nu} = S^{\mu \nu} + L^{\mu \nu} . \qquad \text{(23)}
```

Show that the orbital part $`L^{\mu \nu}`$ has the same form as that of a scalar, i.e.

<a id="eq-24"></a>

```math
L^{\mu \nu} = \int d^{3} x \left( x^{\mu} \Theta^{0 \nu} - x^{\nu} \Theta^{0 \mu} \right) \qquad \text{(24)}
```

where $`\Theta^{\mu \nu}`$ is the energy-momentum tensor you obtained in 2(a). Show that the spin part $`S^{\mu \nu}`$ can be written as

<a id="eq-25"></a>

```math
S^{\mu \nu} = - \int d^{3} x\psi^{\dagger} \Sigma^{\mu \nu} \psi . \qquad \text{(25)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Express the $`S^{\mu \nu}`$ in terms of $`a_{\vec{k}}^{( s )} , ( a_{\vec{k}}^{( s )} )^{\dagger}`$ and $`c_{\vec{k}}^{( s )} , ( c_{\vec{k}}^{( s )} )^{\dagger}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>From the expression you obtained from part (c) for $`S^{ij}`$, keep only the time-independent part, which we will denote as $`\tilde{S}^{ij}`$. Define

<a id="eq-26"></a>

```math
\vec{J}^{2} \equiv \frac{1}{2} \tilde{S}^{ij} \tilde{S}_{ij} . \qquad \text{(26)}
```

Show that the one-particle states constructed by acting $`( a_{\vec{k}}^{( s )} )^{\dagger}`$ and $`( c_{\vec{k}}^{( s )} )^{\dagger}`$ with $`\vec{k} = 0`$ (i.e. in the rest frame) on the vacuum are eigenstates of $`\vec{J}^{2}`$ with eigenvalues corresponding to that of a spin-$`\frac{1}{2}`$ particle.

<a id="note-2"></a>_Note: the reason that we need not worry about the time-dependent part of_ $`S^{ij}`$ _is that the part will be canceled by a contribution from_ $`L^{ij} . M^{ij}`$ _is conserved: so the time dependent parts of_ $`S^{ij}`$ _and_ $`L^{ij}`$ _have to cancel each other._

<a id="note-3"></a>_Note: the restriction to the rest frame is important here as_ $`S_{ij}`$ _is not covariant under a Lorentz transformation. A covariant version of it is called the Pauli-Lubanski pseudovector, which we will not go into here._

</div>

</div>


---

[← Problem Set 7 Solutions](52-problem-set-7-solutions.md) · [Contents](00-contents.md) · [Problem Set 8 Solutions →](54-problem-set-8-solutions.md)
