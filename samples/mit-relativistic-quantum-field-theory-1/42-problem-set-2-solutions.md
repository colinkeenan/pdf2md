[← Problem Set 2](41-problem-set-2.md) · [Contents](00-contents.md) · [Problem Set 3 →](43-problem-set-3.md)

---

# Problem Set 2 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_02sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-2-solutions"></a>8.323 Problem Set 2 Solutions

**February 21, 2023**

</div>

<a id="question-1"></a>**Question 1: A Problem with Relativistic Quantum Mechanics (20 points)**<br>
The Schrödfinger equation for a free non-relativistic particle is:

```math
i\partial_{t} \psi ( \vec{x} ,t ) = - \frac{1}{2 m} \nabla^{2} \psi ( \vec{x} ,t )
```

The generalization of the above equation to a free relativistic particle is the so-called Klein-Gordon equation

```math
\partial_{t}^{2} \psi ( \vec{x} ,t ) -\nabla^{2} \psi ( \vec{x} ,t ) + m^{2} \psi ( \vec{x} ,t ) = 0
```

We emphasize that in both these equations, $`\psi ( \vec{x} ,t )`$ is interpreted as a wave function for the dynamical variable $`\vec{x} ( t )`$, rather than a dynamical field.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>As a reminder, derive from the Schrödinger equation the continuity equation for the probability

```math
\partial_{t} \rho + \nabla \cdot \vec{J} = 0
```

where

```math
\rho = | \psi |^{2} , \quad \vec{J} = - \frac{i}{2 m} ( \psi^{*} \nabla \psi - \psi \nabla \psi^{*} )
```

</div>

We compute:

```math
\partial_{t} \rho = \psi \partial_{t} \psi^{*} + \psi^{*} \partial_{t} \psi = - \frac{i}{2 m} \left( \psi \vec{\nabla}^{2} \psi^{*} - \psi^{*} \vec{\nabla}^{2} \psi \right)
```

```math
= \frac{i}{2 m} \vec{\nabla} \cdot \left( \psi^{*} \vec{\nabla} \psi - \psi \vec{\nabla} \psi^{*} \right) = - \vec{\nabla} \cdot \vec{J}
```

where we use the Schrödinger equation in the second equality.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Suppose $`\psi ( \vec{x} ,t )`$ has the plane wave form, i.e.

```math
\psi ( \vec{x} ,t ) \propto e^{i \vec{k} \cdot \vec{x}}
```

for some real vector $`\vec{k}`$. Find the solutions to the Klein-Gordon equation above.

</div>

We substitute the ansatz $`\psi ( \mathbf{x} ,t ) = e^{i \mathbf{k} \cdot \mathbf{x}} \phi ( t )`$ into the Klein-Gordon equation to get an equation for $`\phi ( t )`$:

```math
\partial_{t}^{2} \phi + ( \mathbf{k}^{2} + m^{2} ) \phi = 0
```

This has plane-wave solutions of positive and negative frequencies,

```math
\phi ( t ) = Ae^{- i\omega_{\mathbf{k}} t} + Be^{i\omega_{\mathbf{k}} t} , \quad \omega_{\mathbf{k}} = \sqrt{\mathbf{k}^{2} + m^{2}}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_02sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a> <sup>Hence, the Klein-Gordon equation has solutions</sup>

```math
\psi ( \vec{x} ,t ) = Ae^{i ( - \omega_{\mathbf{k}} t + \mathbf{k} \cdot \mathbf{x} )} + Be^{i ( \omega_{\mathbf{k}} t + \mathbf{k} \cdot \mathbf{x} )}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Show that the Klein-Gordon equation also leads to a continuity equation, with $`\rho`$ and $`\vec{J}`$ now given by

```math
\rho = \frac{i}{2 m} ( \psi^{*} \partial_{t} \psi - \psi \partial_{t} \psi^{*} ) . \quad \vec{J} = - \frac{i}{2 m} ( \psi^{*} \nabla \psi - \psi \nabla \psi^{*} )
```

</div>

In the same way as in part (a), we compute:

```math
\partial_{t} \rho = \frac{i}{2 m} \left( \psi^{*} \partial_{t}^{2} \psi - \psi \partial_{t}^{2} \psi^{*} \right) = \frac{i}{2 m} ( \psi^{*} \nabla^{2} \psi - \psi \nabla^{2} \psi^{*} ) = - \vec{\nabla} \cdot \vec{J}
```

where we use the Klein-Gordon equation in the second equality.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Argue that this $`\rho`$ cannot be interpreted as a probability density.

</div>

We write

```math
\rho = \frac{i}{2 m} ( \psi^{*} \partial_{t} \psi - \psi \partial_{t} \psi^{*} ) = \frac{1}{m} \operatorname{Im} ( \psi \partial_{t} \psi^{*} )
```

Any proper probability density must be positive definite, i.e. $`\rho \geq 0`$. This is not the case here. For instance, for the plane wave solution $`A = 0`$, $`B`$ from (b) we compute

```math
\rho = \operatorname{Im} \left( Be^{i\omega_{\mathbf{k}} t + i \mathbf{k} \cdot \mathbf{x}} ( - i\omega_{\mathbf{k}} ) Be^{- i\omega_{\mathbf{k}} t - i \mathbf{k} \cdot \mathbf{x}} \right) = - B^{2} \omega_{\mathbf{k}} < 0
```

Since $`\omega_{\mathbf{k}} = \sqrt{\mathbf{k}^{2} + m^{2}} > 0`$, the existence of negative-frequency solutions means that $`\rho`$ cannot be positive definite, and cannot be interpreted as a probability density.

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_02sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<a id="question-2"></a>**Question 2: Commutation relations of creation and annihilation operators (20 points)**<br>
For the real scalar field theory discussed in lecture,

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2}
```

we showed that the time-evolution of the quantum operator $`\phi ( \mathbf{x} ,t )`$ is given by

```math
\phi ( \mathbf{x} ,t ) = \int đ^{2} k \frac{1}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\mathbf{k}} u_{\mathbf{k}} ( \mathbf{x} ,t ) + a_{\mathbf{k}}^{\dagger} u_{\mathbf{k}}^{*} ( \mathbf{x} ,t ) \right)
```

where

```math
\omega_{\mathbf{k}} = \sqrt{\mathbf{k}^{2} + m^{2}} , \quad u_{\mathbf{k}} = e^{- i\omega_{\mathbf{k}} t + i \mathbf{k} \cdot \mathbf{x}}
```

We use $`\pi ( \mathbf{x} ,t )`$ to denote the momentum density conjugate to $`\phi`$. The canonical commutation relations among $`\phi`$ and $`\pi`$ are

```math
[ \phi ( \mathbf{x} ,t ) ,\phi ( \mathbf{x}^{\prime} ,t ) ] = [ \pi ( \mathbf{x} ,t ) ,\pi ( \mathbf{x}^{\prime} ,t ) ] = 0 , \quad [ \phi ( \mathbf{x} ,t ) ,\pi ( \mathbf{x}^{\prime} ,t ) ] = i\delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that it is enough to impose the canonical commutation relations at $`t = 0`$. That is, once we impose them at $`t = 0`$, then the relations at general $`t`$ are automatically satisfied.

<a id="note"></a>Note: this statement in fact applies not only to $`V ( \phi ) = \tfrac{1}{2} m^{2} \phi^{2}`$, but any potential $`V ( \phi )`$.

</div>

In the Heisenberg picture we have:

```math
[ A ( \mathbf{x} ,t ) ,B ( \mathbf{x}^{\prime} ,t ) ] = [ e^{iHt} A ( \mathbf{x} , 0 ) e^{- iHt} ,e^{iHt} B ( \mathbf{x}^{\prime} , 0 ) e^{- iHt} ] = e^{iHt} [ A ( \mathbf{x} , 0 ) ,B ( \mathbf{x}^{\prime} , 0 ) ] e^{- iHt}
```

Now let us impose the canonical commutation relations at $`t = 0`$. Then, it follows that

```math
[ \phi ( \mathbf{x} ,t ) ,\phi ( \mathbf{x}^{\prime} ,t ) ] = [ \pi ( \mathbf{x} ,t ) ,\pi ( \mathbf{x}^{\prime} ,t ) ] = e^{iHt} 0 e^{- iHt} = 0
```

```math
[ \phi ( \mathbf{x} ,t ) ,\pi ( \mathbf{x}^{\prime} ,t ) ] = e^{iHt} i\delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} ) e^{- iHt} = i\delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} )
```

These are again precisely the canonical commutation relations, now at generic $`t`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Express $`a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger}`$ in terms of $`\phi ( \mathbf{k} )`$ and $`\pi ( \mathbf{k} )`$, where $`\phi ( \mathbf{k} )`$ and $`\pi ( \mathbf{k} )`$ are Fourier transforms of $`\phi ( \mathbf{x} ,t = 0 )`$ and $`\pi ( \mathbf{x} ,t = 0 )`$, e.g.

```math
\phi ( \mathbf{k} ) = \int d^{3} xe^{- i \mathbf{k} \cdot \mathbf{x}} \phi ( \mathbf{x} ,t = 0 )
```

</div>

We start with the mode expansions for $`\phi ( \mathbf{x} ,t )`$ and $`\pi ( \mathbf{x} ,t )`$

```math
\phi ( \mathbf{x} ,t ) = \int đ^{3} k \frac{1}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\mathbf{k}} e^{- i\omega_{\mathbf{k}} t + i \mathbf{k} \cdot \mathbf{x}} + a_{\mathbf{k}}^{\dagger} e^{i\omega_{\mathbf{k}} t - i \mathbf{k} \cdot \mathbf{x}} \right)
```

```math
\pi ( \mathbf{x} ,t ) = - i \int đ^{3} k \sqrt{\frac{\omega_{\mathbf{k}}}{2}} \left( a_{\mathbf{k}} e^{- i\omega_{\mathbf{k}} t + i \mathbf{k} \cdot \mathbf{x}} - a_{\mathbf{k}}^{\dagger} e^{i\omega_{\mathbf{k}} t - i \mathbf{k} \cdot \mathbf{x}} \right)
```

This is almost of the form of a Fourier transform, and by changing variables of one of the terms from $`\mathbf{k} \to - \mathbf{k}`$ we have

```math
\phi ( \mathbf{k} ,t ) = \frac{1}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\mathbf{k}} e^{- i\omega_{\mathbf{k}} t} + a_{- \mathbf{k}}^{\dagger} e^{i\omega_{\mathbf{k}} t} \right)
```

```math
\pi ( \mathbf{k} ,t ) = - i \sqrt{\frac{\omega_{\mathbf{k}}}{2}} \left( a_{\mathbf{k}} e^{- i\omega_{\mathbf{k}} t} - a_{- \mathbf{k}}^{\dagger} e^{i\omega_{\mathbf{k}} t} \right)
```

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_02sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

Now, observe that the equations are decoupled in $`\mathbf{k}`$. We can take $`t = 0`$ and solve this as a regular system of equations for $`a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger}`$.

<a id="eq-1"></a>

```math
\begin{aligned} a_{\mathbf{k}} &= \sqrt{\frac{\omega_{\mathbf{k}}}{2}} \phi ( \mathbf{k} ) + i \sqrt{\frac{1}{2 \omega_{\mathbf{k}}}} \pi ( \mathbf{k} ) \\ a_{\mathbf{k}}^{\dagger} &= \sqrt{\frac{\omega_{\mathbf{k}}}{2}} \phi ( - \mathbf{k} ) - i \sqrt{\frac{1}{2 \omega_{\mathbf{k}}}} \pi ( - \mathbf{k} ) \end{aligned} \qquad \text{(1)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Using the expressions derived in part (b), deduce the commutation relations

```math
[ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}} ] , \quad [ a_{\mathbf{k}}^{\dagger} ,a_{\mathbf{k}^{\prime}}^{\dagger} ] , \quad [ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}}^{\dagger} ]
```

from the commutation relations above at $`t = 0`$.

</div>

It is useful to take the Fourier transform $`\mathcal{F}`$ (from position to momentum space) of the $`t = 0`$ canonical commutation relations:

```math
[ \phi ( \mathbf{k} ) ,\phi ( \mathbf{k}^{\prime} ) ] = [ \pi ( \mathbf{k} ) ,\pi ( \mathbf{k}^{\prime} ) ] = \mathcal{F}_{\mathbf{x} \to \mathbf{k}} \circ \mathcal{F}_{\mathbf{x}^{\prime} \to \mathbf{k}^{\prime}} ( 0 ) = 0
```

```math
[ \phi ( \mathbf{k} ) ,\pi ( \mathbf{k}^{\prime} ) ] = \mathcal{F}_{\mathbf{x} \to \mathbf{k}} \circ \mathcal{F}_{\mathbf{x}^{\prime} \to \mathbf{k}^{\prime}} ( i\delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} ) ) = i \int d^{3} \mathbf{x} d^{3} \mathbf{x}^{\prime} e^{- i \mathbf{k} \cdot \mathbf{x}} e^{- i \mathbf{k}^{\prime} \cdot \mathbf{x}^{\prime}} \delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} )
```

```math
= i \int d^{3} \mathbf{x} e^{- i ( \mathbf{k} + \mathbf{k}^{\prime} ) \cdot \mathbf{x}} = i ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} + \mathbf{k}^{\prime} )
```

Now we compute commutators of creation and annihilation operators using the results in (b)

<a id="eq-2"></a>

```math
\begin{aligned} [ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}} ] &= + \frac{i}{2} \left( [ \phi ( \mathbf{k} ) ,\pi ( \mathbf{k}^{\prime} ) ] + [ \pi ( \mathbf{k} ) ,\phi ( \mathbf{k}^{\prime} ) ] \right) = - \frac{1}{2} ( 2 \pi )^{3} ( \delta^{( 3 )} ( \mathbf{k} + \mathbf{k}^{\prime} ) - \delta^{( 3 )} ( \mathbf{k}^{\prime} + \mathbf{k} ) ) = 0 \\ [ a_{\mathbf{k}}^{\dagger} ,a_{\mathbf{k}^{\prime}}^{\dagger} ] &= - \frac{i}{2} \left( [ \phi ( - \mathbf{k} ) ,\pi ( - \mathbf{k}^{\prime} ) ] + [ \pi ( - \mathbf{k} ) ,\phi ( - \mathbf{k}^{\prime} ) ] \right) = - \frac{1}{2} ( 2 \pi )^{3} ( \delta^{( 3 )} ( - \mathbf{k} - \mathbf{k}^{\prime} ) - \delta^{( 3 )} ( - \mathbf{k}^{\prime} - \mathbf{k} ) ) = 0 \\ [ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}}^{\dagger} ] &= + \frac{i}{2} \left( - [ \phi ( \mathbf{k} ) ,\pi ( - \mathbf{k}^{\prime} ) ] + [ \pi ( \mathbf{k} ) ,\phi ( - \mathbf{k}^{\prime} ) ] \right) = - \frac{1}{2} ( 2 \pi )^{3} ( - \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) - \delta^{( 3 )} ( \mathbf{k}^{\prime} - \mathbf{k} ) ) \\ &= ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) \end{aligned} \qquad \text{(2)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_02sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

<a id="question-3"></a>**Question 3: Noether charges in terms of creation and annihilation operators (20 points)** In problem set 1, we obtained the conserved charges associated with spacetime translational symmetries for a complex scalar field theory. The results there can be easily converted to the corresponding expressions for a real scalar field theory.

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Express the Hamiltonian $`H`$ of this theory in terms of $`a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger}`$.

</div>

From problem set 1, we quote

```math
H = \frac{1}{2} \int d^{3} x ( \pi^{2} + ( \nabla \phi )^{2} + m^{2} \phi^{2} )
```

It is convenient to first convert this expression into momentum space, before using the decomposition into creation and annihilation operators. We use the identity:

<a id="eq-3"></a>

```math
\begin{aligned} \int d^{3} \mathbf{x} f ( \mathbf{x} ) g ( \mathbf{x} ) &= \int d^{3} \mathbf{x} d^{3} \mathbf{k} d^{3} \mathbf{k}^{\prime} e^{i ( \mathbf{k} + \mathbf{k}^{\prime} ) \cdot \mathbf{x}} f ( \mathbf{k} ) g ( \mathbf{k}^{\prime} ) \\ &= \frac{1}{( 2 \pi )^{3}} \int d^{3} \mathbf{k} d^{3} \mathbf{k}^{\prime} \delta^{( 3 )} ( \mathbf{k} + \mathbf{k}^{\prime} ) f ( \mathbf{k} ) g ( \mathbf{k}^{\prime} ) = \int đ^{3} \mathbf{k} f ( \mathbf{k} ) g ( - \mathbf{k} ) \end{aligned} \qquad \text{(3)}
```

More generally if there are derivatives acting on $`f`$ or $`g`$, each derivative acting on $`f`$ drags down a factor of $`i \mathbf{k}`$, while each derivative actin on $`g`$ drags down a factor of $`i \mathbf{k}^{\prime}`$, which becomes $`- i \mathbf{k}`$ after performing the $`d^{3} \mathbf{x}`$ integral. We further use the shorthand $`đ x = dx/ 2 \pi`$ ($`đ`$ is to $`d`$ as $`\hbar`$ is to $`h )`$.

Hence, we can now write

```math
H = \frac{1}{2} \int đ^{3} \mathbf{k} \left( \pi ( \mathbf{k} ,t ) \pi ( - \mathbf{k} ,t ) + ( \mathbf{k}^{2} + m^{2} ) \phi ( \mathbf{k} ,t ) \phi ( - \mathbf{k} ,t ) \right)
```

```math
= \frac{1}{2} \int đ^{3} \mathbf{k} \left( \pi ( \mathbf{k} ,t ) \pi ( - \mathbf{k} ,t ) + \omega_{\mathbf{k}}^{2} \phi ( \mathbf{k} ,t ) \phi ( - \mathbf{k} ,t ) \right)
```

```math
= \frac{1}{2} \int đ^{3} \mathbf{k} \frac{\omega_{\mathbf{k}}}{2} \left( a_{\mathbf{k}} ( t ) a_{\mathbf{k}} ( t )^{\dagger} + a_{\mathbf{k}} ( t )^{\dagger} a_{\mathbf{k}} ( t ) \right) = \int đ^{3} \mathbf{k} \omega_{\mathbf{k}} a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}} + \frac{1}{2} ( 2 \pi )^{3} \delta ( 0 ) \int đ^{3} \mathbf{k} \omega_{\mathbf{k}}
```

In the third equality we use the relations (1) from problem 2(b). In the last equality we use the commutator (2) from problem 2(c), as well as the expressions $`a_{\mathbf{k}} ( t ) = e^{- i\omega_{\mathbf{k}} t} a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger} ( t ) = e^{i\omega_{\mathbf{k}} t} a_{\mathbf{k}}^{\dagger}`$. Note that in the above calculation, we showed that the time-dependence cancels explicitly. We could have also used that $`H`$ is conserved to remove the time-dependence immediately by evaluating all fields at $`t = 0`$.

This can be written as

<!-- pdf2md:fix {}_{\dagger} \quad H = \int đ^{3} \mathbf{k} \omega_{\mathbf{k}} N_{\mathbf{k}} + E_{0} -->

```math
H = \int đ^{3} \mathbf{k} \omega_{\mathbf{k}} N_{\mathbf{k}} + E_{0}
```
<!-- mdBun:corrected by="Claude" -->

> [!NOTE]
> **Edited by Claude.** A dagger and an integral sign of the sentence below had come out in this equation; they are back in that sentence (a†ₖaₖ and the integral of E₀), and a loose “k” under it is taken out.

for the number operator <span class="fix" data-was="&#36;&#96;N_{\mathbf{k}} = a_{\mathbf{k}} a_{\mathbf{k}}&#96;&#36;, and zero-point energy &#36;&#96;E_{0} = \frac{1}{2} ( 2 \pi )^{3} \delta ( 0 ) \int đ&#96;&#36;&lt;sup&gt;3&lt;/sup&gt;&#36;&#96;\mathbf{k} \omega_{\mathbf{k}}&#96;&#36;" data-by="Claude">$`N_{\mathbf{k}} = a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}}`$, and zero-point energy $`E_{0} = \frac{1}{2} ( 2 \pi )^{3} \delta ( 0 ) \int đ^{3} \mathbf{k} \omega_{\mathbf{k}}`$</span>.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Express the conserved charges $`P^{i}`$ for spatial translations, in terms of $`a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger}`$.

</div>

Again we quote the charges from problem set 1, and use (3) to write it in momentum space.

```math
P^{i} = \int d^{3} \mathbf{x} \pi \partial^{i} \phi = - i \int đ^{3} \mathbf{k} \pi ( \mathbf{k} ,t ) \phi ( - \mathbf{k} ,t ) k^{i}
```

```math
= \frac{1}{2} \int đ^{3} \mathbf{k} k^{i} \left( a_{\mathbf{k}} ( t ) - a_{- \mathbf{k}} ( t )^{\dagger} \right) \left( a_{- \mathbf{k}} ( t ) + a_{\mathbf{k}} ( t )^{\dagger} \right)
```

```math
= \frac{1}{2} \int đ^{3} \mathbf{k} k^{i} \left( a_{\mathbf{k}} a_{- \mathbf{k}} e^{- 2 i\omega_{\mathbf{k}} t} + a_{\mathbf{k}} a_{\mathbf{k}}^{\dagger} - a_{- \mathbf{k}}^{\dagger} a_{- \mathbf{k}} - a_{- \mathbf{k}}^{\dagger} a_{\mathbf{k}}^{\dagger} e^{2 i\omega_{\mathbf{k}} t} \right)
```

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_02sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

In the third equality we use the relations (1) from problem 2(b). Observe that due to the $`k^{i}`$ factor and the commutation relations (2), the first and fourth terms in our final expression are odd under the change of variables $`\mathbf{k} \to - \mathbf{k}`$, so they must vanish. Therefore,

```math
P^{i} = \frac{1}{2} \int đ^{3} \mathbf{k} k^{i} \left( a_{\mathbf{k}} a_{\mathbf{k}}^{\dagger} + a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}} \right) = \int đ^{3} \mathbf{k} k^{i} a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}} + \frac{1}{2} \int đ^{3} \mathbf{k} ( 2 \pi )^{3} \delta^{( 3 )} ( 0 ) k^{i} = \int đ^{3} \mathbf{k} k^{i} N_{\mathbf{k}}
```

In the second equality we use the commutator (2), and in the third equality we note that the last term vanishes because the integrand is $`\mathbf{k}`$-odd.

We may combine this with the expression for $`H`$ in part (a) to write

<a id="eq-4"></a>

```math
P^{\mu} = \int đ^{3} \mathbf{k} k^{\mu} N_{\mathbf{k}} + \delta^{\mu 0} E_{0} , \quad k^{0} = \omega_{\mathbf{k}} \qquad \text{(4)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Starting with

```math
\phi ( 0 , 0 ) = \int đ^{3} k \frac{1}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\mathbf{k}} + a_{\mathbf{k}}^{\dagger} \right)
```

show that under the action of translation operators,

```math
\phi ( \mathbf{x} ,t ) = e^{iHt - iP^{i} x^{i}} \phi ( 0 , 0 ) e^{- iHt + iP^{i} x^{i}}
```

<a id="hint"></a>Hint: this problem becomes trivial using the following formula for a harmonic oscillator,

<!-- pdf2md:fix e^{i\alpha N} ae^{- i\alpha N} = e^{- i\alpha} a, \quad N = a^{\dagger} a -->

```math
e^{i\alpha N} ae^{- i\alpha N} = e^{- i\alpha} a, \quad N = a^{\dagger} a
```

</div>

The formula in the hint follows from the Baker-Campbell-Hausdorff (BCH) formula,

```math
e^{X} Ye^{- X} = Y + [ X,Y ] + \frac{1}{2 !} [ X, [ X,Y ] ] + \cdots
```

We check:

```math
[ i\alpha N,a ] = i\alpha [ a^{\dagger} a,a ] = - i\alpha a
```

```math
e^{i\alpha N} ae^{- i\alpha N} = a + ( - i\alpha ) a + \frac{1}{2 !} ( - i\alpha )^{2} a + \cdots = e^{- i\alpha} a
```

and similarly, $`e^{- i\alpha N} a^{\dagger} e^{- i\alpha N} = e^{i\alpha} a^{\dagger}`$.

Now we generalize. For $`\alpha ( \mathbf{k}^{\prime} )`$ a real-valued function,

<a id="eq-5"></a>

```math
\begin{aligned} e^{i \int đ^{3} \mathbf{k}^{\prime} \alpha ( \mathbf{k}^{\prime} ) N_{\mathbf{k}^{\prime}}} a_{\mathbf{k}} e^{- i \int đ^{3} \mathbf{k}^{\prime} \alpha ( \mathbf{k}^{\prime} ) N_{\mathbf{k}^{\prime}}} &= e^{i \int đ^{3} \mathbf{k}^{\prime} \delta ( \mathbf{k} - \mathbf{k}^{\prime} ) \alpha ( \mathbf{k}^{\prime} ) N_{\mathbf{k}^{\prime}}} a_{\mathbf{k}} e^{- i \int đ^{3} \mathbf{k}^{\prime} \delta ( \mathbf{k} - \mathbf{k}^{\prime} ) \alpha ( \mathbf{k}^{\prime} ) N_{\mathbf{k}^{\prime}}} \\ &= e^{i\alpha ( \mathbf{k} ) N_{\mathbf{k}}} a_{\mathbf{k}} e^{- i\alpha ( \mathbf{k} ) N_{\mathbf{k}}} = e^{- i\alpha ( \mathbf{k} )} a_{\mathbf{k}} \end{aligned} \qquad \text{(5)}
```

In the first equality, we use that the 2 sets of operators $`\{ \alpha_{\mathbf{k}} ,\alpha_{\mathbf{k}}^{\dagger} ,N_{\mathbf{k}} \}`$ and $`\{ \alpha_{\mathbf{k}^{\prime}} ,\alpha_{\mathbf{k}^{\prime}}^{\dagger} ,N_{\mathbf{k}^{\prime}} \}`$ commute with each other for $`\mathbf{k} \neq \mathbf{k}^{\prime}`$. This allows us to move all but the $`\mathbf{k}^{\prime} = \mathbf{k}`$ exponentials on the left-hand side past the $`a_{\mathbf{k}}`$ factor, where it cancels out with the exponentials on the right. Note that for this, it is essential that $`\alpha ( \mathbf{k}^{\prime} )`$ is a real-valued function. The last equality follows from the instance of the BCH formula derived above. In the same way, we have that

<a id="eq-6"></a>

```math
e^{i \int đ^{3} \mathbf{k}^{\prime} \alpha ( \mathbf{k}^{\prime} ) N_{\mathbf{k} \prime}} a_{\mathbf{k}}^{\dagger} e^{- i \int đ^{3} \mathbf{k}^{\prime} \alpha ( \mathbf{k}^{\prime} ) N_{\mathbf{k} \prime}} = e^{i\alpha ( \mathbf{k} )} a_{\mathbf{k}}^{\dagger} \qquad \text{(6)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p7" href="pdf/mit8_323_s23_pset_02sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a>

Using our expressions for $`H`$ and $`P^{i}`$ in part (a) and (b), identities (5)-(6) allow us to compute

```math
e^{i ( Ht - P^{i} x^{i} )} a_{\mathbf{k}} e^{- i ( Ht - P^{i} x^{i} )} = e^{i \int đ^{3} \mathbf{k}^{\prime} ( \omega_{\mathbf{k} \prime} t - \mathbf{k}^{\prime} \cdot \mathbf{x} ) N_{\mathbf{k} \prime} + iE_{0} t} a_{\mathbf{k}} e^{- i \int đ^{3} \mathbf{k}^{\prime} ( \omega_{\mathbf{k} \prime} t - \mathbf{k}^{\prime} \cdot \mathbf{x} ) N_{\mathbf{k} \prime} - iE_{0} t}
```

```math
= e^{i \int đ^{3} \mathbf{k}^{\prime} ( \omega_{\mathbf{k} \prime} t - \mathbf{k}^{\prime} \cdot \mathbf{x} ) N_{\mathbf{k} \prime}} a_{\mathbf{k}} e^{- i \int đ^{3} \mathbf{k}^{\prime} ( \omega_{\mathbf{k} \prime} t - \mathbf{k}^{\prime} \cdot \mathbf{x} ) N_{\mathbf{k} \prime}} = e^{- i ( \omega_{\mathbf{k}} t - \mathbf{k} \cdot \mathbf{x} )} a_{\mathbf{k}}
```

```math
e^{i ( Ht - P^{i} x^{i} )} a_{\mathbf{k}}^{\dagger} e^{- i ( Ht - P^{i} x^{i} )} = e^{i \int đ^{3} \mathbf{k}^{\prime} ( \omega_{\mathbf{k} \prime} t - \mathbf{k}^{\prime} \cdot \mathbf{x} ) N_{\mathbf{k} \prime}} a_{\mathbf{k}}^{\dagger} e^{- i \int đ^{3} \mathbf{k}^{\prime} ( \omega_{\mathbf{k} \prime} t - \mathbf{k}^{\prime} \cdot \mathbf{x} ) N_{\mathbf{k} \prime}} = e^{i ( \omega_{\mathbf{k}} t - \mathbf{k} \cdot \mathbf{x} )} a_{\mathbf{k}}^{\dagger}
```

Finally, we get

```math
e^{i ( Ht - P^{i} x^{i} )} \phi ( 0 , 0 ) e^{- i ( Ht - P^{i} x^{i} )} = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} e^{i ( Ht - P^{i} x^{i} )} ( a_{\mathbf{k}} + a_{\mathbf{k}}^{\dagger} ) e^{- i ( Ht - P^{i} x^{i} )}
```

```math
= \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} ( a_{\mathbf{k}} e^{- i ( \omega_{\mathbf{k}} t - \mathbf{k} \cdot \mathbf{x} )} + a_{\mathbf{k}}^{\dagger} e^{i ( \omega_{\mathbf{k}} t - \mathbf{k} \cdot \mathbf{x} )} ) = \phi ( \mathbf{x} ,t )
```

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p8" href="pdf/mit8_323_s23_pset_02sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a>

<a id="question-4"></a>**Question 4: Noether charges for Lorentz symmetries of a real scalar (20 points + 10 bonus)** In this problem we work out the conserved currents corresponding to the Lorentz symmetries of a real scalar theory,

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Consider an infinitesimal Lorentz transformation

```math
\Lambda_{\mu}^{\nu} = \delta_{\mu}^{\nu} + \omega_{\mu}{}^{\nu}
```

where $`\omega_{\mu \nu} = - \omega_{\nu \mu}`$ are infinitesimal numbers. Show that this satisfies

```math
\Lambda_{\mu}{}^{\rho} \eta_{\rho \lambda} \Lambda_{\nu}{}^{\lambda} = \eta_{\mu \nu}
```

to first order in $`\omega_{\mu \nu}`$, so this does give a Lorentz transformation.

</div>

We compute:

```math
\Lambda_{\mu}{}^{\rho}\eta_{\rho\lambda}\Lambda_{\nu}{}^{\lambda} = (\delta_{\mu}{}^{\rho} + \omega_{\mu}{}^{\rho})\eta_{\rho\lambda}(\delta_{\nu}{}^{\lambda} + \omega_{\nu}{}^{\lambda}) = (\eta_{\mu\lambda} + \omega_{\mu\lambda})(\delta_{\nu}{}^{\lambda} - \omega_{\nu}{}^{\lambda})
```

```math
= \eta_{\mu \nu} + \omega_{\mu \nu} - \omega_{\mu \nu} + \omega_{\mu \lambda} \omega^{\lambda}{}_{\mu} = \eta_{\mu \nu} + \mathcal{O} ( \omega^{2} )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Write down how $`\phi`$ transforms under an infinitesimal Lorentz transformation, and show that the conserved Noether current for this transformation can be written as

```math
J^{\mu \lambda \nu} = x^{\lambda} T^{\mu \nu} - x^{\nu} T^{\mu \lambda}
```

where $`T^{\mu \nu}`$ is the conserved energy-momentum tensor derived in problem set 1.

</div>

A Lorentz scalar field transforms in a way obeying $`\phi^{\prime} ( x^{\prime} ) = \phi ( x )`$. Therefore, under an infinitesimal Lorentz transformation, the scalar field $`\phi`$ transforms as

```math
\delta \phi = \phi^{\prime} ( x ) - \phi ( x ) = \phi ( ( \Lambda^{- 1} )^{\mu}{}_{\nu} x^{\nu} ) - \phi ( x^{\nu} ) = \phi ( ( \delta^{\mu}{}_{\nu} - \omega^{\mu}{}_{\nu} ) x^{\nu} ) - \phi ( x^{\nu} ) = - \omega^{\mu}{}_{\nu} x^{\nu} \partial_{\mu} \phi
```

where in the last equality we Taylor expand $`\phi ( x^{\mu} - \omega^{\mu}{}_{\nu} x^{\nu} ) = - \omega^{\mu}{}_{\nu} x^{\nu} \partial_{\mu} \phi`$.

Using this, the Lagrangian density transforms as

```math
\delta \mathcal{L} = \mathcal{L}[\phi'] - \mathcal{L}[\phi] = \mathcal{L}[\phi - \omega^{\lambda}_{\nu} x^{\nu} \partial_{\lambda} \phi] - \mathcal{L}[\phi] = -\omega^{\lambda}_{\nu} x^{\nu} \partial_{\lambda} \phi \frac{\partial \mathcal{L}}{\partial \phi} = -\omega^{\lambda}_{\nu} x^{\nu} \partial_{\lambda} \mathcal{L} = -\partial_{\lambda} (\omega^{\lambda}_{\nu} x^{\nu} \mathcal{L})
```

We expand only to first order in $`\omega`$. In the final equality, we use that $`\omega_{\mu \nu}`$ is antisymmetric, i.e.

```math
\partial_{\lambda} ( \omega^{\lambda}{}_{\nu} x^{\nu} f ( x ) ) = \omega^{\lambda}{}_{\nu} \delta_{\lambda}^{\nu} f ( x ) + \omega^{\lambda}{}_{\nu} x^{\nu} \partial_{\lambda} f ( x ) = \omega^{\lambda}{}_{\lambda} f ( x ) + \omega^{\lambda}{}_{\nu} x^{\nu} \partial_{\lambda} f ( x ) = \omega^{\lambda}{}_{\nu} x^{\nu} \partial_{\lambda} f ( x )
```

Hence, $`\delta \mathcal{L} = \partial_{\mu} \mathcal{F}^{\mu}`$, for $`\mathcal{F}^{\mu} = - \omega^{\mu}{}_{\nu} x^{\nu} \mathcal{L}`$<br>
The Noether current for the transformation parameterized by $`\omega_{\lambda \nu}`$ is given by

```math
j^{\mu} = - \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi )} \delta \phi - \mathcal{F}^{\mu} = \omega^{\lambda}{}_{\nu} x^{\nu} \partial^{\mu} \phi \partial_{\lambda} \phi + \omega^{\mu}{}_{\nu} x^{\nu} \mathcal{L}
```

```math
= \omega_{\lambda \nu} x^{\nu} ( \partial^{\mu} \phi \partial^{\lambda} \phi + \eta^{\mu \lambda} \mathcal{L} ) = \omega_{\lambda \nu} x^{\nu} T^{\mu \lambda}
```

for the energy-momentum tensor from problem set 1 (now with a real scalar):

```math
T^{\mu \nu} = \partial^{\mu} \phi \partial^{\nu} \phi + \eta^{\mu \nu} \mathcal{L} = \partial^{\mu} \phi \partial^{\nu} \phi - \frac{1}{2} \eta^{\mu \nu} ( \partial_{\rho} \phi \partial^{\rho} \phi + m^{2} \phi^{2} )
```

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p9" href="pdf/mit8_323_s23_pset_02sol.pdf#page=9" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a>

Note that $`\omega_{\lambda \nu}`$ is an arbitrary antisymmetric tensor which parameterizes our infinitesimal transformation. In total we have an antisymmetric tensor worth of conserved currents, which we can package in $`J^{\mu \lambda \nu}`$:

```math
J^{\mu \lambda \nu} = x^{\lambda} T^{\mu \nu} - x^{\nu} T^{\mu \lambda} , \quad j^{\mu} = - \frac{1}{2} \omega_{\lambda \nu} J^{\mu \lambda \nu}
```

In writing $`J^{\mu \lambda \nu}`$ we have made the antisymmetry in $`\lambda`$ and $`\nu`$ manifest by explicitly antisymmetrizing over these indices.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Using conservation of the energy-momentum tensor, verify that the current in (b) is conserved, i.e.

```math
\partial_{\mu} J^{\mu \lambda \nu} = 0
```

</div>

We compute:

```math
\partial_{\mu} J^{\mu \lambda \nu} = \partial_{\mu} ( x^{\lambda} T^{\mu \nu} - x^{\nu} T^{\mu \lambda} ) = \delta_{\mu}{}^{\lambda} T^{\mu \nu} + x^{\lambda} \partial_{\mu} T^{\mu \nu} - \delta_{\mu}^{\nu} T^{\mu \lambda} - x^{\nu} \partial_{\mu} T^{\mu \lambda}
```

```math
= T^{\lambda \nu} - T^{\nu \lambda} = 0
```

In the 3rd equality we used the conservation law $`\partial_{\mu} T^{\mu \nu} = 0`$, and in the 4th equality we used from problem set 1 that $`T^{\mu \nu} = T^{\nu \mu}`$ is symmetric.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>(**Bonus problem**) Consider the conserved charges associated with $`J^{\mu \lambda \nu}`$,

```math
M^{\lambda \nu} = \int d^{3} xJ^{0 \lambda \nu}
```

</div>

Express the conserved charges $`M^{\mu \nu}`$ for the Lorentz symmetries of this theory in terms of $`a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger}`$. From part (b), we have

```math
M^{\mu \nu} = \int d^{3} xJ^{0 \mu \nu} = \int d^{3} x ( x^{\mu} T^{0 \nu} - x^{\nu} T^{0 \mu} )
```

This is antisymmetric in $`\mu`$ and $`\nu`$, so we need to compute $`M^{0 i}`$ and $`M^{ij}`$. To do this, we need to expand $`T^{0 \mu}`$ in terms of creation and annihilation operators:

```math
T^{0 \mu} = - \pi \partial^{\mu} \phi - \frac{1}{2} \eta^{0 \mu} \left( - \pi^{2} + ( \nabla \phi )^{2} + m^{2} \phi^{2} \right)
```

```math
= \left( \frac{1}{2} ( \pi^{2} + ( \nabla \phi )^{2} + m^{2} \phi^{2} ) , - \pi \partial^{i} \phi \right) = ( \mathcal{H} ( x ) , \mathcal{P}^{i} ( x ) )
```

Since $`M^{\mu \nu}`$ are conserved currents, we can compute them at $`t = 0`$.

First, we need the identity

<a id="eq-7"></a>

```math
\begin{aligned} \int d^{3} \mathbf{x} x^{i} f ( \mathbf{x} ) g ( \mathbf{x} ) &= \int d^{3} \mathbf{x} d^{3} \mathbf{k} d^{3} \mathbf{k}^{\prime} e^{i ( \mathbf{k} + \mathbf{k}^{\prime} ) \cdot \mathbf{x}} x^{i} f ( \mathbf{k} ) g ( \mathbf{k}^{\prime} ) \\ &= \frac{1}{( 2 \pi )^{3}} \int d^{3} \mathbf{k} d^{3} \mathbf{k}^{\prime} ( - i\partial_{k_{i}} \delta^{( 3 )} ( \mathbf{k} + \mathbf{k}^{\prime} ) ) f ( \mathbf{k} ) g ( \mathbf{k}^{\prime} ) = i \int đ^{3} \mathbf{k} \partial_{k_{i}} f ( \mathbf{k} ) g ( - \mathbf{k} ) \end{aligned} \qquad \text{(7)}
```

where we have used integration by parts in the last equality. More generally if there are derivatives acting on $`f`$ or $`g`$, each derivative acting on $`f`$ drags down a factor of $`i \mathbf{k}`$, while each derivative actin on $`g`$ drags down a factor of $`i \mathbf{k}^{\prime}`$, which becomes $`- i \mathbf{k}`$ after performing the $`d^{3} \mathbf{x}`$ integral.

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=9" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p10" href="pdf/mit8_323_s23_pset_02sol.pdf#page=10" target="_blank" title="This page in the PDF"><sup>[p. 10]</sup></a> <sup>Now we are ready to compute</sup>

```math
M^{0 i} = \int d^{3} \mathbf{x} ( t \mathcal{P}^{i} ( x ) - x^{i} \mathcal{H} ( x ) ) |_{t = 0} = - \frac{1}{2} \int d^{3} \mathbf{x} x^{i} ( \pi^{2} + ( \nabla \phi )^{2} + m^{2} \phi^{2} )
```

```math
= - \frac{i}{2} \int đ^{3} \mathbf{k} \left( \partial_{k_{i}} \pi ( \mathbf{k} ) \pi ( - \mathbf{k} ) + \omega_{\mathbf{k}}^{2} \partial_{k_{i}} \phi ( \mathbf{k} ) \phi ( - \mathbf{k} ) \right)
```

```math
\begin{aligned} &= - \frac{i}{4} \int đ^{3} \mathbf{k} \left( - \partial_{k_{i}} ( \sqrt{\omega_{\mathbf{k}}} ( a_{\mathbf{k}} - a_{- \mathbf{k}}^{\dagger} ) ) \cdot ( \sqrt{\omega_{\mathbf{k}}} ( a_{- \mathbf{k}} - a_{\mathbf{k}}^{\dagger} ) ) \right. \\ & \quad \left. + \omega_{\mathbf{k}}^{2} \partial_{k_{i}} ( \frac{1}{\sqrt{\omega_{\mathbf{k}}}} ( a_{\mathbf{k}} + a_{- \mathbf{k}}^{\dagger} ) ) \cdot ( \frac{1}{\sqrt{\omega_{\mathbf{k}}}} ( a_{- \mathbf{k}} + a_{\mathbf{k}}^{\dagger} ) ) \right) \end{aligned}
```

```math
= + \frac{i}{4} \int đ^{3} \mathbf{k} \left( ( k^{i} + \omega_{\mathbf{k}} \partial_{k_{i}} ) ( a_{\mathbf{k}} - a_{- \mathbf{k}}^{\dagger} ) \cdot ( a_{- \mathbf{k}} - a_{\mathbf{k}}^{\dagger} ) + ( k^{i} - \omega_{\mathbf{k}} \partial_{k_{i}} ) ( a_{\mathbf{k}} + a_{- \mathbf{k}}^{\dagger} ) \cdot ( a_{- \mathbf{k}} + a_{\mathbf{k}}^{\dagger} ) \right)
```

```math
= - \frac{i}{2} \int đ^{3} \mathbf{k} \omega_{\mathbf{k}} \left( ( \partial_{k_{i}} a_{\mathbf{k}} ) a_{\mathbf{k}}^{\dagger} + ( \partial_{k_{i}} a_{- \mathbf{k}}^{\dagger} ) a_{- \mathbf{k}} \right) = - \frac{i}{2} \int đ^{3} \mathbf{k} \omega_{\mathbf{k}} \left( ( \partial_{k_{i}} a_{\mathbf{k}} ) a_{\mathbf{k}}^{\dagger} - ( \partial_{k_{i}} a_{\mathbf{k}}^{\dagger} ) a_{\mathbf{k}} \right)
```

```math
= - \frac{i}{2} \int đ^{3} \mathbf{k} \omega_{\mathbf{k}} \left( a_{\mathbf{k}}^{\dagger} ( \partial_{k_{i}} a_{\mathbf{k}} ) + ( 2 \pi )^{3} \partial_{k_{i}} \delta ( \mathbf{k} - \mathbf{k}^{\prime} ) |_{\mathbf{k}^{\prime} = \mathbf{k}} - ( \partial_{k_{i}} a_{\mathbf{k}}^{\dagger} ) a_{\mathbf{k}} \right)
```

```math
= - \frac{i}{2} \int đ^{3} \mathbf{k} \omega_{\mathbf{k}} \left( a_{\mathbf{k}}^{\dagger} ( \partial_{k_{i}} a_{\mathbf{k}} ) - ( \partial_{k_{i}} a_{\mathbf{k}}^{\dagger} ) a_{\mathbf{k}} \right)
```

Line 2 follows from identity (7). Line 5 is obtained by noting that all but 2 terms in the integrand of line 4 either cancel out or are odd. In line 6 we use the identity obtained by taking the $`\mathbf{k}`$-derivative of $`[ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}}^{\dagger} ] = ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )`$, and evaluating at $`\mathbf{k}^{\prime} = \mathbf{k}`$. Finally, to reach line 7 we use that the $`\delta^{( 3 )}`$-term in line 6 is odd.

In a similar way, we can also compute for $`i \neq j`$ (since $`M^{ii} = 0`$ by asymmetry)

```math
M^{ij} = \int d^{3} \mathbf{x} ( x^{i} \mathcal{P}^{j} ( x ) - x^{j} \mathcal{P}^{i} ( x ) ) = - \int d^{3} \mathbf{x} ( x^{i} \pi \partial^{j} \phi - x^{j} \pi \partial^{i} \phi )
```

```math
= \frac{1}{2} \int đ^{3} \mathbf{k} \left( k^{j} \pi ( \mathbf{k} ) \partial_{k_{i}} \phi ( - \mathbf{k} ) - ( i \leftrightarrow j ) \right)
```

```math
= - \frac{i}{4} \int đ^{3} \mathbf{k} \left( k^{j} \sqrt{\omega_{\mathbf{k}}} ( a_{\mathbf{k}} - a_{- \mathbf{k}}^{\dagger} ) \cdot \partial_{k_{i}} ( \frac{1}{\sqrt{\omega_{\mathbf{k}}}} ( a_{- \mathbf{k}} + a_{\mathbf{k}}^{\dagger} ) ) - ( i \leftrightarrow j ) \right)
```

```math
= - \frac{i}{4} \int đ^{3} \mathbf{k} \left( k^{j} ( a_{\mathbf{k}} - a_{- \mathbf{k}}^{\dagger} ) \cdot \left( - \frac{k^{i}}{\omega_{\mathbf{k}}} + \partial_{k_{i}} \right) ( a_{- \mathbf{k}} + a_{\mathbf{k}}^{\dagger} ) - ( i \leftrightarrow j ) \right)
```

```math
= - \frac{i}{4} \int đ^{3} \mathbf{k} k^{j} \left( a_{\mathbf{k}} \partial_{k_{i}} a_{- \mathbf{k}} + a_{\mathbf{k}} \partial_{k_{i}} a_{\mathbf{k}}^{\dagger} - a_{- \mathbf{k}}^{\dagger} \partial_{k_{i}} a_{- \mathbf{k}} - a_{- \mathbf{k}}^{\dagger} \partial_{k_{i}} a_{\mathbf{k}}^{\dagger} \right) - ( i \leftrightarrow j )
```

```math
= - \frac{i}{4} \int đ^{3} \mathbf{k} k^{j} \left( a_{\mathbf{k}} \partial_{k_{i}} a_{\mathbf{k}}^{\dagger} - a_{- \mathbf{k}}^{\dagger} \partial_{k_{i}} a_{- \mathbf{k}} \right) - ( i \leftrightarrow j )
```

```math
= - \frac{i}{4} \int đ^{3} \mathbf{k} k^{j} \left( - ( \partial_{k_{i}} a_{\mathbf{k}} ) a_{\mathbf{k}}^{\dagger} - a_{\mathbf{k}}^{\dagger} ( \partial_{k_{i}} a_{\mathbf{k}} ) \right) - ( i \leftrightarrow j )
```

```math
= - \frac{i}{4} \int đ^{3} \mathbf{k} k^{j} \left( ( 2 \pi )^{3} \partial_{k_{i}} \delta ( \mathbf{k} - \mathbf{k}^{\prime} ) |_{\mathbf{k}^{\prime} = \mathbf{k}} - 2 a_{\mathbf{k}}^{\dagger} ( \partial_{k_{i}} a_{\mathbf{k}} ) \right) - ( i \leftrightarrow j )
```

```math
= - \frac{i}{2} \int đ^{3} \mathbf{k} \left( k^{i} a_{\mathbf{k}}^{\dagger} ( \partial_{k_{j}} a_{\mathbf{k}} ) - k^{j} ( \partial_{k_{i}} a_{\mathbf{k}}^{\dagger} ) a_{\mathbf{k}} \right)
```

where we make ample use of integration by parts, drop total-derivative terms, and use $`i \neq j`$ to completely ignore having to deal with $`\propto \partial_{k_{i}} k^{j}`$ terms.

Physically, the conserved quantities are the center of mass velocities $`M^{0 i}`$ and angular momenta $`M^{ij}`$.

<div align="right"><a href="pdf/mit8_323_s23_pset_02sol.pdf#page=10" target="_blank" title="This page in the PDF"><sup>[p. 10]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p11" href="pdf/mit8_323_s23_pset_02sol.pdf#page=11" target="_blank" title="This page in the PDF"><sup>[p. 11]</sup></a> <sup>Altogether, we may write</sup>

```math
M^{\mu \nu} = - \frac{i}{2} \int đ^{3} \mathbf{k} k^{\mu} ( a_{\mathbf{k}}^{\dagger} \partial_{k_{\nu}} a_{\mathbf{k}} - \partial_{k_{\nu}} a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}} ) - ( \mu \to \nu ) , \quad k^{0} = \omega_{\mathbf{k}}
```


---

[← Problem Set 2](41-problem-set-2.md) · [Contents](00-contents.md) · [Problem Set 3 →](43-problem-set-3.md)
