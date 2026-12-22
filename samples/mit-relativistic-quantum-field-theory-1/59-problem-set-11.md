[← Problem Set 10 Solutions](58-problem-set-10-solutions.md) · [Contents](00-contents.md) · [Problem Set 11 Solutions →](60-problem-set-11-solutions.md)

---

# Problem Set 11

<a id="00-front-matter"></a>


<a id="01-quantum-field-theory-i-8-323-spring-2023-assignment-11"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset11.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>

## Quantum Field Theory I (8.323) Spring 2023 Assignment 11

Apr. 25, 2023

- Please remember to put **your name** at the top of your paper.

<a id="readings"></a>**Readings**

- Peskin & Schroeder Chap. 9.4

**Notes:**

<a id="problem-set-11"></a>**Problem Set 11**

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">1. </span>**Quantization of Maxwell in the Lorentz gauge: null states and residual gauge transformations (50 points)**<br>
In the Lorentz gauge we consider the action

<a id="eq-1"></a>

```math
\mathcal{L} = - \frac{1}{4} F_{\mu \nu} F^{\mu \nu} - \frac{\xi}{2} ( \partial_{\mu} A^{\mu} )^{2} \qquad \text{(1)}
```

where $`\xi`$ is an arbitrary real parameter (and different $`\xi`$’s give equivalent theories). It is convenient to take $`\xi = 1`$, in which case

<a id="eq-2"></a>

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} A_{\nu} \partial^{\mu} A^{\nu} . \qquad \text{(2)}
```

The complete set of solutions to operator equations following from (2)

<a id="eq-3"></a>

```math
A_{\mu} ( x ) = \int \frac{d^{3} k}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \sum_{\alpha = 0}^{3} \left[ \mathcal{E}_{\mu}^{( \alpha )} a_{\vec{k}}^{( \alpha )} e^{ik \cdot x} + \mathcal{E}_{\mu}^{( \alpha ) *} ( a_{\vec{k}}^{( \alpha )} )^{\dagger} e^{- ik \cdot x} \right] \qquad \text{(3)}
```

where $`\omega_{\vec{k}} = | \vec{k} |`$ and $`k^{\mu} = ( | \vec{k} | , \vec{k} ) . \mathcal{E}_{\mu}^{( \alpha )}`$ are polarization vectors defined by

<a id="eq-4"></a>

```math
\mathcal{E}_{\mu}^{( 0 )} = ( 1 , \vec{0} ) , \quad \mathcal{E}_{\mu}^{( 3 )} = \left( 0 , \frac{\vec{k}}{| \vec{k} |} \right) , \quad \mathcal{E}_{\mu}^{( 1 , 2 )} = ( 0 , \vec{\epsilon}_{1 , 2} ) , \quad \vec{\epsilon}_{1 , 2} \cdot \vec{k} = 0 \qquad \text{(4)}
```

where $`\vec{\epsilon}_{1 , 2}`$ are orthogonal unit-norm spatial vectors.

<div align="right"><a href="pdf/mit8_323_s23_pset11.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset11.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

With canonical commutation relations

<a id="eq-5"></a>

```math
[ A_{\mu} ( t, \vec{x} ) ,\pi^{\nu} ( t^{\prime} \vec{x}^{\prime} ) ] = i\delta_{\mu}^{\nu} \delta^{( 3 )} ( \vec{x} - \vec{x}^{\prime} ) , \quad \pi^{\mu} = \partial_{0} A^{\mu} \qquad \text{(5)}
```

we find that

<a id="eq-6"></a>

```math
[ a_{\vec{k}}^{( \alpha )} , ( a_{\vec{k}^{\prime}}^{( \beta )} )^{\dagger} ] = \eta^{\alpha \beta} ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}^{\prime} ) \qquad \text{(6)}
```

with all other commutators vanishing. We define the vacuum as

<a id="eq-7"></a>

```math
a_{\vec{k}}^{( \alpha )} | 0 \rangle = 0 , \quad \forall \alpha , \vec{k} \qquad \text{(7)}
```

and the “big” Hilbert space is defined as

<a id="eq-8"></a>

```math
\mathcal{H}_{\text{ big }} = \{| \psi \rangle \text{ obtained by acting } ( a_{\vec{k}}^{( \alpha )} )^{\dagger} \text{ on } | 0 \rangle \} . \qquad \text{(8)}
```

As discussed in lecture, $`\mathcal{H}_{\text{ big }}`$ contains states with negative norms, and thus unphysical states. Indeed $`\mathcal{H}_{\text{ big }}`$ follows from (2), which by itself is not the Maxwell theory.

To obtain the Maxwell theory we still need to impose $`\partial_{\mu} A^{\mu} = 0`$ and get rid of the residual gauge freedom. In this problem we will guide you to do this. We will see that by imposing $`\partial_{\mu} A^{\mu} = 0`$ we get rid of the negative-norm unphysical states in $`\mathcal{H}_{\text{ big }}`$. But this is not enough. We will observe that some states possess zero norm, which can be attributed to the presence of residual gauge freedom. By eliminating these null states, we obtain the physical Hilbert space, which contains only two transverse massless degrees of freedom rather than four. The enforcement of $`\partial_{\mu} A^{\mu} = 0`$ at the quantum level is subtle. Remember that in the Coulomb gauge, classically we apply the gauge condition $`\nabla \cdot \vec{A} = 0`$ as part of the equations of motion, which becomes an operator equation at the quantum level. In the Lorentz gauge, classically we only need to impose “boundary conditions” to ensure that the equation $`\partial^{2} ( \partial_{\mu} A^{\mu} ) = 0`$ has the trivial solution $`\partial_{\mu} A^{\mu} = 0`$. This implies that, at the quantum level, we cannot enforce $`\partial_{\mu} A^{\mu} = 0`$ as an operator equation (as you will check yourself below). Instead, we will have to do something weaker, imposing a variant of it as a condition on the physical states.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Calculate

<a id="eq-9"></a>

```math
[ A_{0} ( t, \vec{x} ) ,\partial_{\mu} A^{\mu} ( t. \vec{x}^{\prime} ) ] \qquad \text{(9)}
```

and from your result explain why we cannot impose $`\partial_{\mu} A^{\mu} = 0`$ as an operator equation.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>We also cannot impose that “physical states” satisfy

<a id="eq-10"></a>

```math
\partial_{\mu} A^{\mu} | \psi \rangle = 0 \qquad \text{(10)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset11.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset11.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

as $`\partial_{\mu} A^{\mu} | 0 \rangle \neq 0`$. We do want to keep $`| 0 \rangle`$ to be a physical state. So to define physical states we need a weaker condition. It turns out the condition that eliminates all negative norm states while keeping the vacuum $`| 0 \rangle`$ is

<a id="eq-11"></a>

```math
\partial^{\mu} A_{\mu}^{( - )} | \psi \rangle = 0 \qquad \text{(11)}
```

where $`A_{\mu}^{( - )}`$ denotes the annihilation part of $`A_{\mu}`$. We now impose that physical states should satisfy (11) and denote the set of physical states in $`\mathcal{H}_{\text{ big }}`$ to be $`\mathcal{H}_{\text{ small }}`$.

Show that there is no negative-norm state in $`\mathcal{H}_{\text{ small }}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Show that

<a id="eq-12"></a>

```math
\langle \psi^{\prime} | \partial_{\mu} A^{\mu} | \psi \rangle = 0 , \quad \forall | \psi \rangle , | \psi^{\prime} \rangle \in \mathcal{H}_{\text{ small }} , \qquad \text{(12)}
```

that is, $`\partial_{\mu} A^{\mu}`$ has zero matrix element among states in $`\mathcal{H}_{\text{ small }}`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Introduce

<a id="eq-13"></a>

```math
b_{\vec{k}}^{( \pm )} = \frac{1}{\sqrt{2}} \left( a_{\vec{k}}^{3} \pm a_{\vec{k}}^{0} \right) , \quad ( b_{\vec{k}}^{( \pm )} )^{\dagger} = \frac{1}{\sqrt{2}} \left( a_{\vec{k}}^{3 \dagger} \pm a_{\vec{k}}^{0 \dagger} \right) . \qquad \text{(13)}
```

Show that the physical state condition (11) can be written as

<a id="eq-14"></a>

```math
b_{\vec{k}}^{( + )} | \psi \rangle = 0 . \qquad \text{(14)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>We are not done yet as $`\mathcal{H}_{\text{ small }}`$ still contain zero-norm states. To see this, first work out the commutation relations

<a id="eq-15"></a>

```math
[ b_{\vec{k}}^{+} , ( b_{\vec{k}^{\prime}}^{+} )^{\dagger} ] , \quad [ b_{\vec{k}}^{-} , ( b_{\vec{k}^{\prime}}^{-} )^{\dagger} ] , \quad [ b_{\vec{k}}^{+} , ( b_{\vec{k}^{\prime}}^{-} )^{\dagger} ] , \quad [ b_{\vec{k}}^{-} , ( b_{\vec{k}^{\prime}}^{+} )^{\dagger} ] . \qquad \text{(15)}
```

and show that $`\mathcal{H}_{\text{ small }}`$ can also be described as

$`\mathcal{H}_{\text{ small }} = \{`$ all states obtained by acting $`( a_{\vec{k}}^{1} )^{\dagger} , ( a_{\vec{k}}^{2} )^{\dagger} , ( b_{\vec{k}}^{+} )^{\dagger}`$ on $`| 0 \rangle \} .`$ (16)

In other words, a physical state can have no $`( b_{\vec{k}}^{-} )^{\dagger}`$ excitations.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(f) </span>Show that any state $`| \psi \rangle`$ in $`\mathcal{H}_{\text{ small }}`$ with nonzero $`( b_{\vec{k}}^{+} )^{\dagger}`$ excitations has zero norm and its overlap with any state in $`\mathcal{H}_{\text{ small }}`$ is zero. Such states (which are called null states) clearly cannot have any physical significance.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(g) </span>Show that any state with nonzero norm then must have the form

<a id="eq-17"></a>

```math
| \psi \rangle = | \psi_{T} \rangle + | \chi \rangle \qquad \text{(17)}
```

where $`| \psi_{T} \rangle`$ contains only excitations of $`( a_{\vec{k}}^{1} )^{\dagger} , ( a_{\vec{k}}^{2} )^{\dagger}`$ (i.e. transverse components) and $`| \chi \rangle`$ is a null state.

$`| \psi \rangle`$ should be physically equivalent to $`| \psi_{T} \rangle`$ as they differ only by a null state.

<div align="right"><a href="pdf/mit8_323_s23_pset11.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset11.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

We can then forget about the null states and define

<a id="eq-18"></a>

```math
\mathcal{H}_{\text{ phys }} = \{| \psi_{T} \rangle \} . \qquad \text{(18)}
```

$`\mathcal{H}_{\text{ phys }}`$ contains only positive-norm states and is identical to that obtained in the Coulomb gauge.

_This concludes the discussion of quantization in the Lorentz gauge. For the rest the problem we explore a bit further the nature of null states and their physical interpretation._

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(h) </span>Let us call excitations of $`( b_{\vec{k}}^{+} )^{\dagger}`$ null photons. To understand the physical interpretation of a null photon, let us consider the “wave function” $`\chi_{\mu} ( x )`$ of the single null photon state

<a id="eq-19"></a>

```math
\chi_{\mu} ( x ) = \left\langle 0 \middle| A_{\mu} ( x ) \middle| \vec{k} , + \right\rangle , \quad | \vec{k} , + \rangle = \sqrt{2 \omega_{\vec{k}}} ( b_{\vec{k}}^{+} )^{\dagger} | 0 \rangle . \qquad \text{(19)}
```

Note that the above definition of wave function $`\chi_{\mu} ( x )`$ is the straightforward generalization to vector field of our previous discussion for a scalar field. Show that $`\chi_{\mu} ( x )`$ can be written as

<a id="eq-20"></a>

```math
\chi_{\mu} ( x ) = \partial_{\mu} \lambda ( x ) \qquad \text{(20)}
```

where $`\lambda ( x )`$ is some function which satisfies the equation for a massless scalar

<a id="eq-21"></a>

```math
\partial_{\mu} \partial^{\mu} \lambda = 0 . \qquad \text{(21)}
```

This shows that a null photon can be interpreted as a gauge transformation from the vacuum.

[Recall that the Lorentz gauge $`\partial_{\mu} A_{\mu} = 0`$ leaves residual gauge transformations

<a id="eq-22"></a>

```math
A_{\mu} \to A_{\mu} + \partial_{\mu} \lambda , \quad \partial_{\mu} \partial^{\mu} \lambda = 0 . \qquad \text{(22)}
```

Thus $`\chi_{\mu} ( x )`$ can be considered as a residual gauge transformation from $`A_{\mu} = 0 . ]`$

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(i) </span>Show that the conclusion of part (h) holds for any wave packet of a null photon

<a id="eq-23"></a>

```math
| f \rangle = \int d^{3} \vec{k} f ( \vec{k} ) | \vec{k} , + \rangle , \qquad \text{(23)}
```

i.e. the wave function for $`| f \rangle`$ again has the form of a residual gauge transformation from $`A_{\mu} = 0`$.

</div>

</div>

<div class="item" style="clear:both;padding-left:1.2em">

<span style="display:inline-block;white-space:nowrap;width:1.2em;margin-left:-1.2em">2. </span>**Casimir effect in one dimension (30 points)**<br>
Until now, we have disregarded the vacuum’s zero-point energy as an unobservable (infinite) shift in the energy scale. However, as Casimir demonstrated in<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="pdf/mit8_323_s23_pset11.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p5" href="pdf/mit8_323_s23_pset11.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></span> 1948, _differences_ in vacuum zero-point energies are, however, observable. This phenomenon is known as the Casimir effect. A simplest example of the Casimir effect is a small attractive force between two close parallel conducting plates, due to quantum vacuum fluctuations of the electromagnetic field. The force is caused by change in vacuum energy of the electromagnetic field that results from the boundary conditions imposed by the plates.

In this problem we will explore the Casimir effect. For technical simplicity, we will consider a toy version of the effect, which captures all the essential physics. As we have learned, after quantization the electromagnetic field has the same number of degrees of freedom as two massless scalar fields. So we will consider a massless scalar field instead of the Maxwell theory. Also instead of three spatial dimensions we consider one spatial dimension.

Consider a free, _massless_, real scalar field $`\phi`$ in one spatial dimension, i.e.

<a id="eq-24"></a>

```math
S = - \frac{1}{2} \int dxdt\partial_{\mu} \phi \partial^{\mu} \phi . \qquad \text{(24)}
```

The vacuum of the system has an infinite zero-point energy. Let us denote it by $`E_{0}`$. Now imagine we put two “plates” at $`x = 0`$ and $`x = a`$ such that $`\phi`$ is required to vanish at the location of the plates,<sup><a id="fnref-1-1" href="#fn-1-1">1</a></sup> i.e.

<a id="eq-25"></a>

```math
\phi ( x = 0 ,t ) = \phi ( x = a,t ) = 0 . \qquad \text{(25)}
```

Adding plates which imposes additional boundary conditions on $`\phi`$ disturbs the vacuum, and results in a different zero-point energy $`E ( a )`$.

Even though both $`E_{0}`$ and $`E ( a )`$ are infinite, their difference turns out to be finite and physically meaningful. In fact the difference

<a id="eq-26"></a>

```math
U ( a ) = E ( a ) - E_{0} \qquad \text{(26)}
```

can be considered as the potential energy between the two plates. Changing $`a`$ modifies the potential energy and results in a force between the plates which can be measured experimentally!

In this problem I will guide you to calculate $`U ( a )`$. As you learned in calculus, taking the differences between infinities is a highly dangerous thing to do. One can in principle get any answer. So we will need to be very careful.

Both $`E_{0}`$ and $`E_{a}`$ have two sources of infinities, one from the infinite volume, the other from there are infinite number of _local_ degrees of freedom. It is convenient to separate these two infinities by putting the system in a box with finite size $`L \quad a`$. We will take $`L`$ to infinity at the end of the calculation. More explicitly, we require $`\phi`$ to satisfy a periodic boundary condition

<a id="eq-27"></a>

```math
\phi ( x,t ) = \phi ( x + L,t ) \qquad \text{(27)}
```

</div>

<div class="footnote" style="font-size:0.85em"><hr class="footnote" align="left" width="43%" style="width:43%;height:1px;border:0;margin:1.2em auto 0.7em 0;background:currentColor;opacity:0.6">

<a id="fn-1-1"></a>**1.** In real-life Casimir effects, the plates are simply conducting plates. [↩](#fnref-1-1)

</div>

<div align="right"><a href="pdf/mit8_323_s23_pset11.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset11.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a>

i.e. putting the system on a circle of size $`L`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>In the vacuum (i.e. before putting the plates), write down the mode expansion for $`\phi`$ and calculate its zero-point energy $`E_{0}`$. Your answer should have the form

<a id="eq-28"></a>

```math
E_{0} = \frac{1}{2} \sum_{n} \omega_{n} \qquad \text{(28)}
```

where $`\omega_{n}`$ is the energy for each mode. You should specify both $`\omega_{n}`$ and the range of summation.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Adding the plates separates the system into two segments, one has size $`a`$, the other has size $`L - a`$. In both segments one has Dirichlet boundary conditions (25) at two ends. (Remember the system is on a circle.) So it is enough to work out the story for one of them. Find the mode expansion for $`\phi`$ in the region $`[ 0 ,a ]`$ and zero-point energy $`\varepsilon ( a )`$. Again your answer should have the form

<a id="eq-29"></a>

```math
\varepsilon ( a ) = \frac{1}{2} \sum_{n} \tilde{\omega}_{n} \qquad \text{(29)}
```

and you should specify both $`\tilde{\omega}_{n}`$ and the range of summation. The total zero-point energy of the system in the presence of the plates is thus

<a id="eq-30"></a>

```math
E ( a ) = \varepsilon ( a ) + \varepsilon ( L - a ) . \qquad \text{(30)}
```

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Both sums (28) and (30) are divergent. There is not much sense in taking the difference between them. To take the difference we will first make them finite. We will do this by introducing a “UV cutoff” $`\Lambda`$, i.e. change the sums to<sup><a id="fnref-1-2" href="#fn-1-2">2</a></sup>

<a id="eq-31"></a>

```math
E_0 = \frac{1}{2} \sum_n \omega_n e^{-\frac{\omega_n}{\Lambda}} \qquad \text{(31)}
```

and

<a id="eq-32"></a>

```math
\varepsilon(a) = \frac{1}{2} \sum_{n} \tilde{\omega}_{n} e^{-\frac{\tilde{\omega}_{n}}{\Lambda}} . \qquad \text{(32)}
```

Clearly taking the limit $`\Lambda \to \infty`$ _inside_ the sum we recover (28) and (29). Now evaluate (31) and (32) with a finite $`\Lambda`$.

</div>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Expand the answers you get in part (c) in the limit $`\Lambda \to \infty`$. You will find they become divergent. Keep terms which are divergent and finite, but throw away all terms which go to zero in the limit (i.e. throw away all terms with a negative power of $`\Lambda`$).

</div>

<div class="footnote" style="font-size:0.85em"><hr class="footnote" align="left" width="43%" style="width:43%;height:1px;border:0;margin:1.2em auto 0.7em 0;background:currentColor;opacity:0.6">

<a id="fn-1-2"></a>**2.** Note that by introducing $`\Lambda`$, we suppress the contributions from “high” energy modes with $`\omega_{n} , \tilde{\omega}_{n} \quad \Lambda`$. [↩](#fnref-1-2)

</div>

<div align="right"><a href="pdf/mit8_323_s23_pset11.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p7" href="pdf/mit8_323_s23_pset11.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>From your answers in part (d), find

<a id="eq-33"></a>

```math
U ( a ) = E ( a ) - E_{0} . \qquad \text{(33)}
```

You should find $`U ( a )`$ is finite in the limit $`\Lambda \to \infty`$. Now take the limit $`L \to \infty`$ in $`U ( a )`$, and find the force between the plates in the $`L \to \infty`$ limit.

</div>


---

[← Problem Set 10 Solutions](58-problem-set-10-solutions.md) · [Contents](00-contents.md) · [Problem Set 11 Solutions →](60-problem-set-11-solutions.md)
