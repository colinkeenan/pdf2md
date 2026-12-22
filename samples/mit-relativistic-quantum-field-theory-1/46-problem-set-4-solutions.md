[← Problem Set 4](45-problem-set-4.md) · [Contents](00-contents.md) · [Problem Set 5 →](47-problem-set-5.md)

---

# Problem Set 4 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_04sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-4-solutions"></a>8.323 Problem Set 4 Solutions

**March 7, 2023**

</div>

<a id="question-1"></a>**Question 1: Properties of Wightman and Feynman Functions (20 points)**<br>
(a) For a free scalar field theory, using

```math
U_{\Lambda} a_{\mathbf{k}} U_{\Lambda}^{\dagger} = \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}} , \quad U_{\Lambda} a_{\mathbf{k}}^{\dagger} U_{\Lambda}^{\dagger} = \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}}^{\dagger}
```

show that

```math
U_{\Lambda} \phi ( x ) U_{\Lambda}^{\dagger} = \phi ( \Lambda x )
```

We use the mode expansion for $`\phi ( x )`$, and the transformation properties of the ladder operators:

```math
U_{\Lambda} \phi ( x ) U_{\Lambda}^{\dagger} = U_{\Lambda} \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\mathbf{k}} e^{- ik \cdot x} + a_{\mathbf{k}}^{\dagger} e^{ik \cdot x} \right) U_{\Lambda}^{\dagger} , \quad k^{0} = \omega_{\mathbf{k}}
```

```math
= \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}} e^{- ik \cdot x} + \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}}^{\dagger} e^{ik \cdot x} \right)
```

```math
= \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \sqrt{2 \omega_{\Lambda \mathbf{k}}} \left( a_{\Lambda \mathbf{k}} e^{- ik \cdot x} + a_{\Lambda \mathbf{k}}^{\dagger} e^{ik \cdot x} \right)
```

<!-- pdf2md:fix = \int \frac{đ^{3} \mathbf{k}^{\prime}}{2 \omega_{\mathbf{k}}^{\prime}} \sqrt{2 \omega_{\mathbf{k}}^{\prime}} \left( a_{\mathbf{k}^{\prime}} e^{- ik^{\prime} \cdot \Lambda x} + a_{\mathbf{k}^{\prime}}^{\dagger} e^{ik^{\prime} \cdot \Lambda x} \right) = \phi ( \Lambda x ) -->

```math
= \int \frac{đ^{3} \mathbf{k}^{\prime}}{2 \omega_{\mathbf{k}}^{\prime}} \sqrt{2 \omega_{\mathbf{k}}^{\prime}} \left( a_{\mathbf{k}^{\prime}} e^{- ik^{\prime} \cdot \Lambda x} + a_{\mathbf{k}^{\prime}}^{\dagger} e^{ik^{\prime} \cdot \Lambda x} \right) = \phi ( \Lambda x )
```

where in the last line we make the change of variables $`\mathbf{k}^{\prime} = \Lambda \mathbf{k}`$ (with $`k^{\prime 0} = \omega_{\mathbf{k}^{\prime}}`$), and use that the measure $`đ`$<sup>3</sup>$`\mathbf{k} / 2 \omega_{\mathbf{k}}`$ is Lorentz invariant.

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(b) </span>Now in the subsequent parts, let us consider a general interacting theory, where the mode expansion for $`\phi`$ given in lecture does not apply. But as far as the system is Lorentz and translation invariant,

```math
U_{\Lambda} \phi ( x ) U_{\Lambda}^{\dagger} = \phi ( \Lambda x ) , \quad U_{y} \phi ( x ) U_{y}^{\dagger} = \phi ( x + y )
```

are valid. Use this to prove that for the Wightman function $`G_{+} ( x.x^{\prime} ) : = \langle 0 | \phi ( x ) \phi^{\dagger} ( x^{\prime} ) | 0 \rangle`$, we have

```math
G_{+} ( x,x^{\prime} ) = G_{+} ( x - x^{\prime} )
```

Note that the same is true for the advanced, retarded, and Feynman two-point functions.

</div>

Using the translation-invariance of the vacuum, we have:

```math
G_{+} ( x,x^{\prime} ) = \langle 0 | \phi ( x ) \phi^{\dagger} ( x^{\prime} ) | 0 \rangle = \langle 0 | U_{y} \phi ( x ) U_{y}^{\dagger} U_{y} \phi^{\dagger} ( x^{\prime} ) U_{y}^{\dagger} | 0 \rangle
```

```math
= \langle 0 | \phi ( x + y ) \phi^{\dagger} ( x^{\prime} + y ) | 0 \rangle = G_{+} ( x + y,x^{\prime} + y )
```

Since $`y`$ is arbitrary, we can take $`y = - x^{\prime}`$, which gives the desired result:

```math
G_{+} ( x,x^{\prime} ) = G_{+} ( x - x^{\prime} , 0 ) : = G_{+} ( x - x^{\prime} )
```

<div align="right"><a href="pdf/mit8_323_s23_pset_04sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_04sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a>

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(c) </span>Using $`U_{\Lambda} \phi ( x ) U_{\Lambda}^{\dagger} = \phi ( \Lambda x )`$ and the result of (b), show that one can write $`G_{+} ( x,x^{\prime} )`$ as

```math
G_{+} ( x,x^{\prime} ) = \theta ( t - t^{\prime} ) G ( ( x - x^{\prime} )^{2} ) + \theta ( t^{\prime} - t ) G^{*} ( ( x - x^{\prime} )^{2} )
```

where $`G ( y )`$ is some function which satisfies

```math
G ( y ) = G^{*} ( y ) , \quad \text{ for } y> 0
```

</div>

We apply the same method in (b), except using Lorentz transformations instead of translations:

```math
G_{+} ( x,x^{\prime} ) = \langle 0 | \phi ( x ) \phi^{\dagger} ( x^{\prime} ) | 0 \rangle = \langle 0 | U_{\Lambda} \phi ( x ) U_{\Lambda}^{\dagger} U_{\Lambda} \phi^{\dagger} ( x^{\prime} ) U_{\Lambda}^{\dagger} | 0 \rangle
```

```math
= \langle 0 | \phi ( \Lambda x ) \phi^{\dagger} ( \Lambda x^{\prime} ) | 0 \rangle = G_{+} ( \Lambda ( x - x^{\prime} ) )
```

Therefore, we have $`G_{+} ( x - x^{\prime} ) = G_{+} ( \Lambda ( x - x^{\prime} ) )`$, i.e. our 2-point function is Lorentz invariant. For a given vector $`v^{\mu}`$, there are 2 independent quantities we can build which are invariant under proper orthochronous Lorentz transformations: $`v^{2}`$ and $`\theta ( v^{0} )`$. This follows immediately from definition. Lorentz transformations are (linear) transformations preserving a norm, and orthochronous restricts to those keeping the sign of $`v^{0}`$ fixed. Note that preserving parity gives no additional invariant quantity, as with 3D rotations. Therefore, we have the decomposition

```math
G_{+} ( x,x^{\prime} ) = \theta ( t - t^{\prime} ) G_{1} ( ( x - x^{\prime} )^{2} ) + \theta ( t^{\prime} - t ) G_{2} ( ( x - x^{\prime} )^{2} )
```

Note further that $`G_{1}`$ and $`G_{2}`$ are not independent: complex conjugating this equation and observing $`G_{+} ( x,x^{\prime} ) = G^{*} ( x^{\prime} ,x )`$, we have $`G_{1} ( y ) = G_{2}^{*} ( y )`$. Hence

```math
G_{+} ( x,x^{\prime} ) = \theta ( t - t^{\prime} ) G ( ( x - x^{\prime} )^{2} ) + \theta ( t^{\prime} - t ) G^{*} ( ( x - x^{\prime} )^{2} )
```

Finally for $`y = ( x - x^{\prime} )^{2} > 0`$ one has $`x - x^{\prime}`$ spacelike. Therefore, we can use an SO $`{}^{+} ( 3 , 1 )`$ transformation to go to a frame where $`t^{\prime} >t`$, and a frame where $`t>t^{\prime}`$. Since our expression is Lorentz-invariant, this demands the desired result,

```math
G ( y ) = G^{*} ( y )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Now take $`\phi`$ to be real, and show that for the Feynman function $`G_{F}`$

```math
G_{F} ( x,x^{\prime} ) = G ( ( x - x^{\prime} )^{2} )
```

where the function $`G`$ in the above equation is the same as that in part (c).

</div>

By definition, for $`\phi`$ real we have

```math
G_{F} ( x,x^{\prime} ) = \theta ( t - t^{\prime} ) \langle 0 | \phi ( x ) \phi ( x^{\prime} ) | 0 \rangle + \theta ( t^{\prime} - t ) \langle 0 | \phi ( x^{\prime} ) \phi ( x ) | 0 \rangle = \theta ( t - t^{\prime} ) G_{+} ( x,x^{\prime} ) + \theta ( t^{\prime} - t ) G_{+} ( x^{\prime} ,x )
```

Now we substitute our result from (c) for $`G_{+}`$.

```math
G_{F} ( x,x^{\prime} ) = \theta ( t - t^{\prime} ) \left( \theta ( t - t^{\prime} ) G ( ( x - x^{\prime} )^{2} ) + \theta ( t^{\prime} - t ) G^{*} ( ( x - x^{\prime} )^{2} ) \right)
```

```math
+ \theta ( t^{\prime} - t ) \left( \theta ( t^{\prime} - t ) G ( ( x - x^{\prime} )^{2} ) + \theta ( t - t^{\prime} ) G^{*} ( ( x - x^{\prime} )^{2} ) \right)
```

```math
= \theta ( t - t^{\prime} ) G ( ( x - x^{\prime} )^{2} ) + \theta ( t^{\prime} - t ) G ( ( x - x^{\prime} )^{2} ) = G ( ( x - x^{\prime} )^{2} )
```

where we use that $`\theta ( t - t^{\prime} ) \theta ( t^{\prime} - t ) = 0`$, and $`\theta ( t - t^{\prime} ) + \theta ( t^{\prime} - t ) = 1`$.

<div align="right"><a href="pdf/mit8_323_s23_pset_04sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_04sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a>

<a id="question-2"></a>**Question 2: Particle Production by an External Source (60 points)**<br>
Consider a free scalar field theory with external ‘source’ $`J ( x )`$, whose Lagrangian density can be written

```math
\mathcal{L} = - \frac{1}{2} \partial_{\mu} \phi \partial^{\mu} \phi - \frac{1}{2} m^{2} \phi^{2} + J ( x ) \phi = \mathcal{L}_{0} + J ( x ) \phi
```

where $`\mathcal{L}_{0}`$ is the Lagrangian density for a free scalar, and $`J ( x )`$ is a fixed function. We assume it has the properties

```math
J ( t, \mathbf{x} ) \to 0 , \quad t \to \pm \infty , \quad | \mathbf{x} |\to \infty
```

and its Fourier transform

```math
J ( p ) = \int d^{4} xe^{- ip \cdot x} J ( x )
```

is analytic in the complex $`\omega`$-plane.

Since $`J ( x )`$ depends on time, the system does not have time translation symmetry. In particular, the vacuum at past infinity $`| 0 , - \infty \rangle`$ will be different from the one at future infinity $`| 0 , + \infty \rangle`$. Suppose we start with the vacuum state $`| 0 , - \infty \rangle`$ at $`t = -\infty`$. In the Heisenberg picture, the system remains in the same state $`| 0 , - \infty \rangle`$ at all times. At $`t = + \infty`$, the system is then not in the ground state (as $`| 0 , - \infty \rangle \neq | 0 , + \infty \rangle`$), and contains particle excitations. In other words, turning on a source $`J ( x )`$ has produced particles. Below we will find the relation between $`| 0 , - \infty \rangle`$ and $`| 0 , + \infty \rangle`$, and calculate the probability of producing particles. At $`t = \mp \infty`$, since $`J = 0`$ we have a free theory, and $`\phi`$ can be written

```math
\phi ( x ) \to \phi_{\text{ in } / \text{ out }} ( x ) : = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\text{ in } / \text{ out }} ( \mathbf{k} ) e^{ik \cdot x} + a_{\text{ in } / \text{ out }}^{\dagger} ( \mathbf{k} ) e^{- ik \cdot x} \right) , \quad t \to \mp \infty
```

where

```math
[ a_{\text{ in } / \text{ out }} ( \mathbf{k} ) ,a_{\text{ in } / \text{ out }}^{\dagger} ( \mathbf{k}^{\prime} ) ] = ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )
```

We then define the past/future vacuum as

```math
a_{\text{ in } / \text{ out }} ( \mathbf{k} ) | 0 , \mp \infty \rangle = 0 , \quad \langle 0 , \mp \infty | 0 , \mp \infty \rangle = 1
```

Particles (at past/future infinity) can be defined by acting $`a_{\text{ in } / \text{ out }}^{\dagger}`$ on this vacuum. For example, and $`n`$-particle state at past/future infinity can be written as

```math
| \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , \mp \infty \rangle = \prod_{i = 1}^{n} \sqrt{2 \omega_{\mathbf{k}_{i}}} a_{\text{ in } / \text{ out }}^{\dagger} ( \mathbf{k}_{i} ) | 0 , \mp \infty \rangle
```

with the normalization for a single particle state

```math
\langle \mathbf{k} , \mp \infty | \mathbf{k}^{\prime} , \mp \infty \rangle = 2 \omega_{\mathbf{k}} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )
```

Due to the presence of the external source $`J ( x )`$, the past and future annihilation operators $`a_{\text{ in }}`$ and $`a_{\text{ out }}`$ are different. The field $`\phi ( t, \mathbf{x} )`$ with $`-\infty <t< \infty`$ interpolates between $`\phi_{\text{ in }}`$ and $`\phi_{\text{ out }}`$.

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(a) </span>For general $`t`$, solve the classical equation of motion for this Lagrangian, and show that the solution can be written in a form

<a id="eq-1"></a>

```math
\phi ( x ) = \phi_{0} ( x ) + i \int d^{4} x^{\prime} G ( x - x^{\prime} ) J ( x^{\prime} ) \qquad \text{(1)}
```

<div align="right"><a href="pdf/mit8_323_s23_pset_04sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_04sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a> <sup>where φ0(x) is a solution of the homogeneous equation</sup>

```math
( - \partial^{2} + m^{2} ) \phi_{0} ( x ) = 0
```

and $`G ( x - x^{\prime} )`$ is a Green function satisfying

```math
( - \partial^{2} + m^{2} ) G ( x - x^{\prime} ) = - i\delta^{( 4 )} ( x - x^{\prime} )
```

We discussed various types of Greens functions. Which one should be used here?

</div>

The Euler-Lagrange equations pick up an extra term due from $`J ( x ) \phi`$ in the Lagrangian, and the equation of motion is given by

```math
( \partial^{2} - m^{2} ) \phi = - J
```

We substitute the form for $`\phi ( x )`$ given above into the left-hand side of equation of motion, and show it reproduces the source term.

```math
( \partial^{2} - m^{2} ) \phi = ( \partial^{2} - m^{2} ) \phi_{0} ( x ) + ( \partial^{2} - m^{2} ) i \int d^{4} x^{\prime} G ( x - x^{\prime} ) J ( x^{\prime} )
```

```math
= - i \int d^{4} x^{\prime} ( - \partial_{x}^{2} + m^{2} ) G ( x - x^{\prime} ) J ( x^{\prime} )
```

```math
= - i \int d^{4} x^{\prime} ( - i ) \delta^{( 4 )} ( x - x^{\prime} ) J ( x^{\prime} ) = - J ( x )
```

In the second line we use that $`\phi_{0}`$ solves the homogeneous equation of motion. In the 3rd line we use the defining property of the Greens function as satisfying the inhomogeneous equation of motion with $`\delta`$-source.

Here we should use the retarded Green’s function, as causality requires that the field $`\phi ( t, \mathbf{x} )`$ at time $`t`$ can only be influenced by the source at times $`t^{\prime} <t`$.

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(b) </span>Now consider the quantum theory, and promote $`\phi`$ to a quantum operator, with (1) now an operator equation. Show that $`\phi_{0}`$ in this equation should be given by $`\phi_{\text{ in }}`$.

</div>

We evaluate (1) as we take $`t \to -\infty`$, with $`G = G_{R}`$ the retarded Green’s function. In this regime, $`\theta ( t - t^{\prime} ) = 0`$ for all $`t^{\prime}`$ on which $`J ( x )`$ has support. Hence, $`G_{R} ( x - x^{\prime} ) \propto \theta ( t - t^{\prime} )`$ also vanishes for these $`t^{\prime}`$. We thus compute

```math
\phi ( x ) |_{t \to -\infty} = \phi_{0} ( x ) + i \int d^{4} x^{\prime} G ( x - x^{\prime} ) J ( x^{\prime} ) = \phi_{0} ( x )
```

Finally, we know $`\phi ( x ) |_{t \to -\infty} = \phi_{\text{ in }} ( x )`$. Combining these equations we have $`\phi_{0} ( x ) = \phi_{\text{ in }} ( x )`$, as desired. Note that this equation only makes sense for $`t \to -\infty`$, since this is the domain of $`\phi_{\text{ in }} ( x )`$.

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(c) </span>Evaluate (1) at $`t = + \infty`$ to find the relation between $`a_{\text{ out }} ( \mathbf{k} )`$ and $`a_{\text{ in }} ( \mathbf{k} )`$.

</div>

Recall from class that the retarded Green’s function is

```math
G_{R} ( x - x^{\prime} ) = \theta ( t - t^{\prime} ) \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \left( e^{ik \cdot ( x - x^{\prime} )} - e^{- ik \cdot ( x - x^{\prime} )} \right)
```

For $`t \to + \infty`$, for all points in the support of $`J ( t^{\prime} , \mathbf{x}^{\prime} )`$ we have $`\theta ( t - t^{\prime} ) = 1`$. Using this and the result of

<div align="right"><a href="pdf/mit8_323_s23_pset_04sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_04sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a> <sup>(b), we compute</sup>

```math
\phi_{\text{ out }} ( x ) = \phi ( x ) |_{t \to \infty} ( x ) = \phi_{\text{ in }} ( x ) + i \int d^{4} x^{\prime} G ( x - x^{\prime} ) J ( x^{\prime} )
```

```math
= \phi_{\text{ in }} ( x ) + i \int d^{4} x^{\prime} \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \left( e^{ik \cdot ( x - x^{\prime} )} - e^{- ik \cdot ( x - x^{\prime} )} \right) J ( x^{\prime} )
```

```math
= \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\text{ in }} ( \mathbf{k} ) e^{ik \cdot x} + a_{\text{ in }}^{\dagger} ( \mathbf{k} ) e^{- ik \cdot x} \right) + i \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} \left( e^{ik \cdot x} J ( k ) - e^{- ik \cdot x} J ( - k ) \right)
```

```math
= \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left[ \left( a_{\text{ in }} ( \mathbf{k} ) + i \frac{J ( \mathbf{k} )}{\sqrt{2 \omega_{\mathbf{k}}}} \right) e^{ik \cdot x} + \left( a_{\text{ in }}^{\dagger} ( \mathbf{k} ) - i \frac{J^{*} ( \mathbf{k} )}{\sqrt{2 \omega_{\mathbf{k}}}} \right) e^{- ik \cdot x} \right]
```

Note that the 4-momenta are implicitly evaluated at $`k = ( \omega_{\mathbf{k}} , \mathbf{k} )`$, which is what we mean when we write $`J ( k ) = J ( \mathbf{k} )`$. In the last line, we also use that $`J ( x )`$ is real for a real scalar, so its Fourier transform satisfies $`J ( - k ) = J^{*} ( k )`$.

Finally, we can compare this to the mode expansion

```math
\phi_{\text{ out }} ( x ) : = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( a_{\text{ out }} ( \mathbf{k} ) e^{ik \cdot x} + a_{\text{ out }}^{\dagger} ( \mathbf{k} ) e^{- ik \cdot x} \right)
```

to relate the incoming and outgoing ladder operators,

```math
a_{\text{ out }} = a_{\text{ in }} ( \mathbf{k} ) + i \frac{J ( \mathbf{k} )}{\sqrt{2 \omega_{\mathbf{k}}}} , \quad a_{\text{ out }}^{\dagger} = a_{\text{ in }}^{\dagger} ( \mathbf{k} ) - i \frac{J^{*} ( \mathbf{k} )}{\sqrt{2 \omega_{\mathbf{k}}}}
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(d) </span>Using (c), show that the expectation value $`\lambda`$ for the total number of particles produced is given by

```math
\lambda = \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} | J ( k ) |^{2}
```

</div>

The expectation value for the total number of particles produced is given by taking the expectation of the outgoing number operator with respect to our state. In the Heisenberg picture our state is constant, and is just $`| 0 , - \infty \rangle`$. Therefore,

```math
\lambda = \langle 0 , -\infty | \int đ^{3} \mathbf{k} a_{\text{ out }}^{\dagger} ( \mathbf{k} ) a_{\text{ out }} ( \mathbf{k} ) | 0 , - \infty \rangle
```

```math
= \int đ^{3} \mathbf{k} \langle 0 , -\infty | \left( a_{\text{ in }}^{\dagger} ( \mathbf{k} ) - i \frac{J^{*} ( \mathbf{k} )}{\sqrt{2 \omega_{\mathbf{k}}}} \right) \left( a_{\text{ in }} ( \mathbf{k} ) + i \frac{J ( \mathbf{k} )}{\sqrt{2 \omega_{\mathbf{k}}}} \right) | 0 , - \infty \rangle
```

```math
= \int đ^{3} \mathbf{k} \frac{J^{*} ( \mathbf{k} )}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{J ( \mathbf{k} )}{\sqrt{2 \omega_{\mathbf{k}}}} \langle 0 , -\infty | 0 , - \infty \rangle = \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} | J ( \mathbf{k} ) |^{2}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>Show that we can write

```math
a_{\text{ out }} ( \mathbf{k} ) = S^{\dagger} a_{\text{ in }} ( \mathbf{k} ) S
```

with $`S`$ a unitary operator given by

```math
S = e^{iB} , \quad B = \int d^{4} xJ ( x ) \phi_{\text{ in }} ( x )
```

</div>

We compute this using Baker-Campbell-Hausdorff:

```math
S^{\dagger} a_{\text{ in }} ( \mathbf{k} ) S = e^{- iB} a_{\text{ in }} ( \mathbf{k} ) e^{iB} = a_{\text{ in }} ( \mathbf{k} ) - i [ B,a_{\text{ in }} ( \mathbf{k} ) ] - \frac{1}{2} [ B, [ B,a_{\text{ in }} ( \mathbf{k} ) ] ] + \cdots
```

<div align="right"><a href="pdf/mit8_323_s23_pset_04sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_04sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a> <sup>This series terminates after the second term, since [B, ain(k)] is a c-number:</sup>

```math
[ B,a_{\text{ in }} ( \mathbf{k} ) ] = \int d^{4} xJ ( x ) [ \phi_{\text{ in }} ( x ) ,a_{\text{ in }} ( \mathbf{k} ) ] = \int d^{4} xJ ( x ) \int \frac{đ^{3} k^{\prime}}{\sqrt{2 \omega_{\mathbf{k}}}} [ a_{\text{ in }}^{\dagger} ( \mathbf{k}^{\prime} ) ,a_{\text{ in }} ( \mathbf{k} ) ] e^{- ik^{\prime} \cdot x}
```

```math
= - \frac{1}{\sqrt{2 \omega_{\mathbf{k}}}} \int d^{4} xJ ( x ) e^{- ik \cdot x} = - \frac{1}{\sqrt{2 \omega_{\mathbf{k}}}} J ( \mathbf{k} )
```

Therefore,

```math
S^{\dagger} a_{\text{ in }} ( \mathbf{k} ) S = a_{\text{ in }} ( \mathbf{k} ) + \frac{i}{\sqrt{2 \omega_{\mathbf{k}}}} J ( \mathbf{k} ) = a_{\text{ out }} ( \mathbf{k} )
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(f) </span>Use the result in part (e) to show that

```math
S | 0 , + \infty \rangle = | 0 , - \infty \rangle , \quad S | \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , + \infty \rangle = | \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , - \infty \rangle
```

This indicates that $`S`$ is in fact the $`S`$-matrix operator of the system, i.e. for free theory states $`| \alpha \rangle , | \beta \rangle`$

```math
S_{\beta \alpha} : = \langle \beta , + \infty | \alpha , - \infty \rangle = \langle \beta , -\infty | S | \alpha , - \infty \rangle
```

</div>

To show that the state $`S | 0 , + \infty \rangle`$ is the incoming vacuum, we need to show that it is annihilated by all $`a_{\text{ in }} ( \mathbf{k} )`$, and has the correct normalization. We compute

```math
a_{\text{ in }} ( \mathbf{k} ) S | 0 , + \infty \rangle = SS^{\dagger} a_{\text{ in }} ( \mathbf{k} ) S | 0 , + \infty \rangle = Sa_{\text{ out }} ( \mathbf{k} ) | 0 , + \infty \rangle = 0
```

Furthermore, $`S`$ defined in part (e) is unitary (as both $`J`$ and $`\phi`$ are real), so

```math
\langle 0 , + \infty | S^{\dagger} S | 0 , + \infty \rangle = \langle 0 , + \infty | 0 , + \infty \rangle = 1
```

Therefore $`S | 0 , + \infty \rangle`$ can only differ from $`| 0 , -\infty`$ by a phase, which we can absorb into our definition of $`S`$. We have shown $`S | 0 , + \infty \rangle = | 0 , - \infty \rangle`$.

Now we show the desired equality for $`n`$-particle states:

```math
S | \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , + \infty \rangle = \sqrt{2 \omega_{\mathbf{k}_{1}}} \cdots \sqrt{2 \omega_{\mathbf{k}_{n}}} Sa_{\text{ out }}^{\dagger} ( \mathbf{k}_{1} ) \cdots a_{\text{ out }}^{\dagger} ( \mathbf{k}_{n} ) | 0 , + \infty \rangle
```

```math
= \sqrt{2 \omega_{\mathbf{k}_{1}}} \cdots \sqrt{2 \omega_{\mathbf{k}_{n}}} SS^{\dagger} a_{\text{ in }}^{\dagger} ( \mathbf{k}_{1} ) S \cdots S^{\dagger} a_{\text{ in }}^{\dagger} ( \mathbf{k}_{n} ) S | 0 , + \infty \rangle
```

```math
= \sqrt{2 \omega_{\mathbf{k}_{1}}} \cdots \sqrt{2 \omega_{\mathbf{k}_{n}}} a_{\text{ in }}^{\dagger} ( \mathbf{k}_{1} ) \cdots a_{\text{ in }}^{\dagger} ( \mathbf{k}_{n} ) | 0 , - \infty \rangle
```

```math
= | \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , - \infty \rangle
```

In the 3rd line we use both $`S | 0 , + \infty \rangle = | 0 , - \infty \rangle`$ and the result in (e).

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(g) </span>In the following parts we will compute the probability of computing $`n`$ particles. Before doing that, in this part we develop a technical tool to make that task easier. Show that we can write $`S`$ as

```math
S = e^{iB} = e^{F} e^{G} e^{- \lambda / 2}
```

with $`\lambda`$ as in (d), and

```math
F = i \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} J ( \mathbf{k} ) a_{\text{ in }}^{\dagger} ( \mathbf{k} ) , \quad G = i \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} J ( - \mathbf{k} ) a_{\text{ in }} ( \mathbf{k} )
```

</div>

Again we use the Baker-Campbell-Hausdorff formula, which in one of its forms states that

```math
e^{F} e^{G} = \exp \left( F + G + \frac{1}{2} [ F,G ] + \frac{1}{1 2} [ F, [ F,G ] ] - \frac{1}{1 2} [ G, [ F,G ] ] + \cdots \right)
```

<div align="right"><a href="pdf/mit8_323_s23_pset_04sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p7" href="pdf/mit8_323_s23_pset_04sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a> <sup>We first compute the commutator of F and G:</sup>

```math
[ F,G ] = - \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} J ( \mathbf{k} ) J ( - \mathbf{k}^{\prime} ) [ a_{\text{ in }}^{\dagger} ( \mathbf{k} ) ,a_{\text{ in }} ( \mathbf{k}^{\prime} ) ]
```

```math
= \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} J ( \mathbf{k} ) J ( - \mathbf{k} ) = \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} | J ( \mathbf{k} ) |^{2} = \lambda
```

In the last line we use that $`J ( x )`$ is real, so $`J ( - k ) = J^{*} ( k )`$. This is a $`c`$-number, so all further commutators with operators vanish. The Baker-Campbell-Hausdorff formula reduces to

```math
e^{F} e^{G} = e^{F + G + \lambda / 2} \quad \Rightarrow \quad e^{F} e^{G} e^{- \lambda / 2} = e^{F + G}
```

It remains to compute the right-hand side. We have

```math
F + G = i \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( J ( \mathbf{k} ) a_{\text{ in }}^{\dagger} ( \mathbf{k} ) + J ( - \mathbf{k} ) a_{\text{ in }} ( \mathbf{k} ) \right)
```

```math
= i \int d^{4} xJ ( x ) \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( e^{- ik \cdot x} a_{\text{ in }}^{\dagger} ( \mathbf{k} ) + e^{ik \cdot x} a_{\text{ in }} ( \mathbf{k} ) \right) = i \int d^{4} xJ ( x ) \phi_{\text{ in }} ( x ) = iB
```

Putting everything together, we have the desired result,

```math
e^{F} e^{G} e^{- \lambda / 2} = e^{iB} = S
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(h) </span>Use the results of (f) and (g) to find the vacuum to vacuum probability,

```math
P_{0} = | \langle 0 , + \infty | 0 , - \infty \rangle |^{2}
```

$`P_{0}`$ is the probability of no particle production.

</div>

We compute

```math
P_{0} = | \langle 0 , + \infty | 0 , - \infty \rangle |^{2} = | \langle 0 , -\infty | ( S^{\dagger} )^{\dagger} | 0 , - \infty \rangle |^{2} = e^{- \lambda} | \langle 0 , -\infty | e^{F} e^{G} | 0 , - \infty \rangle |^{2}
```

Note that $`G`$ is a linear combination of $`a_{\text{ in }}`$’s, so $`e^{G} | 0 , - \infty \rangle = e^{0} | 0 , - \infty \rangle = | \infty \rangle`$. Similarly, $`F`$ is a linear combination of $`a_{\text{ in }}^{\dagger}`$’s, so $`\langle 0 , -\infty | e^{F} = \langle 0 , -\infty |`$. We thus find

```math
P_{0} = e^{- \lambda} | \langle 0 , -\infty | 0 , - \infty \rangle |^{2} = e^{- \lambda}
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(i) </span>Use the results of (f) and (g) to show that

```math
\langle \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , + \infty | 0 , - \infty \rangle = i^{n} J ( \mathbf{k}_{1} ) \cdots J ( \mathbf{k}_{n} ) e^{- \lambda / 2}
```

</div>

We compute:

```math
\langle \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , + \infty | 0 , - \infty \rangle = \langle \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , -\infty | S | 0 , - \infty \rangle = e^{- \lambda / 2} \langle \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , -\infty | e^{F} e^{G} | 0 , - \infty \rangle
```

```math
= e^{- \lambda / 2} \sqrt{2 \omega_{\mathbf{k}_{1}}} \cdots \sqrt{2 \omega_{\mathbf{k}_{n}}} \langle 0 , -\infty | a_{\text{ in }} ( \mathbf{k}_{1} ) \cdots a_{\text{ in }} ( \mathbf{k}_{n} ) e^{F} | 0 , - \infty \rangle
```

```math
= \frac{e^{- \lambda / 2}}{n !} \sqrt{2 \omega_{\mathbf{k}_{1}}} \cdots \sqrt{2 \omega_{\mathbf{k}_{n}}} \langle 0 , -\infty | a_{\text{ in }} ( \mathbf{k}_{1} ) \cdots a_{\text{ in }} ( \mathbf{k}_{n} ) F^{n} | 0 , - \infty \rangle
```

In line 1, we use from (f) that $`S | \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , + \infty \rangle = | \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , - \infty \rangle`$, and the decomposition of $`S`$ in (g). In line 2, we use from (b) that $`e^{G} | 0 , - \infty \rangle = | \infty \rangle`$. In line 3, we Taylor expand $`e^{F}`$ explicitly, and keep only the term $`F^{n}`$, as all other terms vanish (a term vanishes unless the number of creation operators equals the number of annihilation operators).

<div align="right"><a href="pdf/mit8_323_s23_pset_04sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p8" href="pdf/mit8_323_s23_pset_04sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a> <sup>To finish the computation, we note that</sup>

```math
a_{\text{ in }} ( \mathbf{k}_{n} ) F^{n} = F^{n} a_{\text{ in }} ( \mathbf{k}_{n} ) + [ a_{\text{ in }} ( \mathbf{k}_{n} ) ,F^{n} ]
```

```math
= F^{n} a_{\text{ in }} ( \mathbf{k}_{n} ) + i^{n} \int \frac{đ^{3} \mathbf{k}_{1}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}_{1}^{\prime}}}} \cdots \frac{đ^{3} \mathbf{k}_{n}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}_{n}^{\prime}}}} J ( \mathbf{k}_{1}^{\prime} ) \cdots J ( \mathbf{k}_{n}^{\prime} ) [ a_{\text{ in }} ( \mathbf{k}_{n} ) ,a_{\text{ in }} ( \mathbf{k}_{1}^{\prime} ) \cdots a_{\text{ in }} ( \mathbf{k}_{n}^{\prime} ) ]
```

```math
= F^{n} a_{\text{ in }} ( \mathbf{k}_{n} ) + n \frac{iJ ( \mathbf{k}_{n} )}{\sqrt{2 \omega_{\mathbf{k}_{n}}}} F^{n - 1}
```

acting both sides on the state $`| 0 , - \infty \rangle`$, the first term on the right vanishes. We can use this result to simplify our previous equation:

```math
\langle \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , + \infty | 0 , - \infty \rangle = \frac{e^{- \lambda / 2}}{n !} \sqrt{2 \omega_{\mathbf{k}_{1}}} \cdots \sqrt{2 \omega_{\mathbf{k}_{n}}} \langle 0 , -\infty | a_{\text{ in }} ( \mathbf{k}_{1} ) \cdots a_{\text{ in }} ( \mathbf{k}_{n} ) F^{n} | 0 , - \infty \rangle
```

```math
= \frac{e^{- \lambda / 2}}{( n - 1 ) !} \sqrt{2 \omega_{\mathbf{k}_{1}}} \cdots \sqrt{2 \omega_{\mathbf{k}_{n - 1}}} iJ ( \mathbf{k}_{n} ) \langle 0 , -\infty | a_{\text{ in }} ( \mathbf{k}_{1} ) \cdots a_{\text{ in }} ( \mathbf{k}_{n - 1} ) F^{n - 1} | 0 , - \infty \rangle
```

By iterating this step $`n`$ times in total, we obtain the desired result,

```math
\langle \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , + \infty | 0 , - \infty \rangle = i^{n} J ( \mathbf{k}_{1} ) \cdots J ( \mathbf{k}_{n} ) e^{- \lambda / 2} \langle 0 , -\infty | 0 , - \infty \rangle
```

```math
= i^{n} J ( \mathbf{k}_{1} ) \cdots J ( \mathbf{k}_{n} ) e^{- \lambda / 2}
```

<div class="item" style="clear:both;padding-left:1.7em">

<span style="display:inline-block;white-space:nowrap;width:1.7em;margin-left:-1.7em">(j) </span>The probability $`dP`$ of finding exactly $`n`$ particles, with one particle each in the ranges $`d^{3} \mathbf{k}_{i}`$ around $`\mathbf{k}_{i}`$, $`1 \leq i \leq n`$, can be shown to be

```math
dP = | \langle \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , + \infty | 0 , - \infty \rangle |^{2} \prod_{i = 1}^{n} \frac{đ^{3} \mathbf{k}_{i}}{2 \omega_{\mathbf{k}_{i}}}
```

Use this formula to show that the probability of finding exactly $`n`$ particles is

```math
P_{n} = e^{- \lambda} \frac{\lambda^{n}}{n !}
```

This is a Poisson distribution with average particle number $`\lambda`$.

</div>

We compute

```math
P_{n} = \frac{1}{n !} \int \prod_{i = 1}^{n} \frac{đ^{3} \mathbf{k}_{i}}{2 \omega_{\mathbf{k}_{i}}} | \langle \mathbf{k}_{1} ,\dots , \mathbf{k}_{n} , + \infty | 0 , - \infty \rangle |^{2} = \frac{1}{n !} \int \prod_{i = 1}^{n} \frac{đ^{3} \mathbf{k}_{i}}{2 \omega_{\mathbf{k}_{i}}} | J ( \mathbf{k}_{1} ) \cdots J ( \mathbf{k}_{n} ) |^{2} e^{- \lambda}
```

```math
= \frac{1}{n !} e^{- \lambda} \left( \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} | J ( \mathbf{k} ) |^{2} \right)^{n} = e^{- \lambda} \frac{\lambda^{n}}{n !}
```

Note that the integration over phase space contains a factor of $`1 /n`$! to avoid overcounting identical particles. In the second equality we use the result from (i).


---

[← Problem Set 4](45-problem-set-4.md) · [Contents](00-contents.md) · [Problem Set 5 →](47-problem-set-5.md)
