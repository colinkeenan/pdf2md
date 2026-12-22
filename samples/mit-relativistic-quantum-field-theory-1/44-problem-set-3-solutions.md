[← Problem Set 3](43-problem-set-3.md) · [Contents](00-contents.md) · [Problem Set 4 →](45-problem-set-4.md)

---

# Problem Set 3 Solutions

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p1" href="pdf/mit8_323_s23_pset_03sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a>


<div align="center">

## <a id="s-8-323-problem-set-3-solutions"></a>8.323 Problem Set 3 Solutions

**February 28, 2023**

</div>

<a id="question-1"></a>**Question 1: Lorentz Transformations for Operators and States (15 points)**<br>
(a) From the commutation relation of creation and annihilation operators $`a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger}`$

```math
[ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}}^{\dagger} ] = ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )
```

and the result of Problem 2(b) of Problem Set 1, argue that $`a_{\mathbf{k}} , a_{\mathbf{k}}^{\dagger}`$ should transform under a Lorentz transformation as

```math
a_{\mathbf{k}} \to \tilde{a}_{\mathbf{k}} = \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}} , \quad a_{\mathbf{k}}^{\dagger} \to \tilde{a}_{\mathbf{k}}^{\dagger} = \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}}^{\dagger}
```

We start with the commutator

```math
[ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}}^{\dagger} ] = ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )
```

The left-hand side transforms to $`[ \tilde{a}_{\mathbf{k}} , \tilde{a}_{\mathbf{k}^{\prime}}^{\dagger} ]`$. Furthermore, since $`\omega_{\mathbf{k}} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )`$ is Lorentz-invariant (Problem 2 of PS1), the right-hand side transforms to

```math
\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}} ( 2 \pi )^{3} \delta^{( 3 )} ( \Lambda \mathbf{k} - \Lambda \mathbf{k}^{\prime} ) = \frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}} [ a_{\Lambda \mathbf{k}} ,a_{\Lambda \mathbf{k}^{\prime}}^{\dagger} ]
```

The transformations of the two sides must be equal, which is satisfied by imposing

```math
a_{\mathbf{k}} \to \tilde{a}_{\mathbf{k}} = \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}} , \quad a_{\mathbf{k}}^{\dagger} \to \tilde{a}_{\mathbf{k}}^{\dagger} = \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}}^{\dagger}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>**Bonus.** Using the expression of $`M_{\mu \nu}`$ of Problem 4(c) of Problem Set 2, compute

```math
\frac{1}{2} [ \omega_{\mu \nu} M^{\mu \nu} ,a_{\mathbf{k}} ] , \quad \frac{1}{2} [ \omega_{\mu \nu} M^{\mu \nu} ,a_{\mathbf{k}}^{\dagger} ]
```

where $`\omega_{\mu \nu} = - \omega_{\nu \mu}`$ are infinitesimal constants. Show that this indeed generates an infinitesimal Lorentz transformation in $`a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger}`$ which is consistent with part (a).

</div>

From Problem Set 2 we quote the result

```math
M^{\mu \nu} = - \frac{i}{2} \int đ^{3} kk^{\mu} \left( a_{\mathbf{k}}^{\dagger} ( \partial_{k_{\nu}} a_{\mathbf{k}} ) - ( \partial_{k_{\nu}} a_{\mathbf{k}}^{\dagger} ) a_{\mathbf{k}} \right) - ( \mu \leftrightarrow \nu ) , \quad \partial_{k_{0}} a_{\mathbf{k}} = 0 , \quad k^{0} = \omega_{\mathbf{k}}
```

By antisymmetry, we have

```math
\omega_{\mu \nu} M^{\mu \nu} = - i \int đ^{3} kk^{\mu} \left( a_{\mathbf{k}}^{\dagger} ( \partial_{k_{\nu}} a_{\mathbf{k}} ) - ( \partial_{k_{\nu}} a_{\mathbf{k}}^{\dagger} ) a_{\mathbf{k}} \right)
```

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 1]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p2" href="pdf/mit8_323_s23_pset_03sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a> <sup>Now we are ready to compute</sup>

<!-- pdf2md:fix [ \omega_{\mu \nu} M^{\mu \nu} ,a_{\mathbf{k}} ] = - i\omega_{\mu \nu} \int đ^{3} k^{\prime} k^{\prime \mu} \left( [ a_{\mathbf{k}^{\prime}}^{\dagger} ,a_{\mathbf{k}} ] ( \partial_{k_{\nu}^{\prime}} a_{\mathbf{k}^{\prime}} ) - [ \partial_{\mathbf{k}_{\nu}^{\prime}} a_{\mathbf{k}^{\prime}}^{\dagger} ,a_{\mathbf{k}} ] a_{\mathbf{k}^{\prime}} \right) \delta_{\nu \neq 0} -->

```math
[ \omega_{\mu \nu} M^{\mu \nu} ,a_{\mathbf{k}} ] = - i\omega_{\mu \nu} \int đ^{3} k^{\prime} k^{\prime \mu} \left( [ a_{\mathbf{k}^{\prime}}^{\dagger} ,a_{\mathbf{k}} ] ( \partial_{k_{\nu}^{\prime}} a_{\mathbf{k}^{\prime}} ) - [ \partial_{\mathbf{k}_{\nu}^{\prime}} a_{\mathbf{k}^{\prime}}^{\dagger} ,a_{\mathbf{k}} ] a_{\mathbf{k}^{\prime}} \right) \delta_{\nu \neq 0}
```

<!-- pdf2md:fix = i\omega_{\mu \nu} \int đ^{3} k^{\prime} k^{\prime \mu} \left( [ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}}^{\dagger} ] ( \partial_{k_{\nu}^{\prime}} a_{\mathbf{k}^{\prime}} ) - [ a_{\mathbf{k}} ,\partial_{\mathbf{k}_{\nu}^{\prime}} a_{\mathbf{k}^{\prime}}^{\dagger} ] a_{\mathbf{k}^{\prime}} \right) \delta_{\nu \neq 0} -->

```math
= i\omega_{\mu \nu} \int đ^{3} k^{\prime} k^{\prime \mu} \left( [ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}}^{\dagger} ] ( \partial_{k_{\nu}^{\prime}} a_{\mathbf{k}^{\prime}} ) - [ a_{\mathbf{k}} ,\partial_{\mathbf{k}_{\nu}^{\prime}} a_{\mathbf{k}^{\prime}}^{\dagger} ] a_{\mathbf{k}^{\prime}} \right) \delta_{\nu \neq 0}
```

We append the $`\delta_{\nu \neq 0}`$ for convenience because the integrand is zero when $`\nu = 0`$ (as we have used the convenient shorthand $`\delta_{k_{0}} a_{\mathbf{k}}`$ := 0). This does nothing at the moment, but it will prevent confusion when we use the ladder-operator commutators, which will give factors like $`\partial_{k^{\prime 0}} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )`$. Moving on,

```math
[ \omega_{\mu \nu} M^{\mu \nu} ,a_{\mathbf{k}} ] = i\omega_{0 i} \int đ^{3} k^{\prime} \omega_{\mathbf{k}^{\prime}} \left( \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) ( \partial_{k_{i}^{\prime}} a_{\mathbf{k}^{\prime}} ) - ( \partial_{k_{i}^{\prime}} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) ) a_{\mathbf{k}^{\prime}} \right)
```

```math
+ i\omega_{ij} \int đ^{3} k^{\prime} k^{\prime i} \left( \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) ( \partial_{k_{j}^{\prime}} a_{\mathbf{k}^{\prime}} ) - ( \partial_{k_{j}^{\prime}} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) ) a_{\mathbf{k}^{\prime}} \right) = ( I ) + ( \text{ II } )
```

Note that the $`\delta_{\nu \neq 0}`$ added in the last step kills any $`\omega_{i 0}`$ term. We first compute the second term:

```math
( \text{ II } ) = i\omega_{ij} \int đ^{3} k^{\prime} \left( k^{\prime i} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) ( \partial_{k_{j}^{\prime}} a_{\mathbf{k}^{\prime}} ) + \partial_{k_{j}^{\prime}} ( k^{\prime i} a_{\mathbf{k}}^{\prime} ) \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) \right)
```

```math
= i\omega_{ij} ( k^{i} \partial_{k_{j}} a_{\mathbf{k}} + \partial_{k_{j}} ( k^{i} a_{\mathbf{k}} ) ) = 2 i\omega_{ij} k^{i} \partial_{k_{j}} a_{\mathbf{k}} + i\omega_{ij} \delta^{ij} a_{\mathbf{k}} = 2 i\omega_{ij} k^{i} \partial_{k_{j}} a_{\mathbf{k}}
```

where in the last equality, the second term vanishes because $`\omega_{ij}`$ is antisymmetric, but $`\delta^{ij}`$ is symmetric. We also have the first term:

```math
( I ) = i\omega_{0 i} \int đ^{3} k^{\prime} \left( \omega_{\mathbf{k}^{\prime}} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) ( \partial_{k_{i}^{\prime}} a_{\mathbf{k}^{\prime}} ) + \partial_{k_{i}^{\prime}} ( \omega_{\mathbf{k}^{\prime}} a_{\mathbf{k}^{\prime}} ) \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) \right)
```

```math
= i\omega_{0 i} ( \omega_{\mathbf{k}} ( \partial_{k_{i}} a_{\mathbf{k}} ) + \partial_{k_{i}} ( \omega_{\mathbf{k}} a_{\mathbf{k}} ) ) = 2 i\omega_{0 i} \omega_{\mathbf{k}} \partial_{k_{i}} a_{\mathbf{k}} + i\omega_{0 i} \frac{k^{i}}{\omega_{\mathbf{k}}} a_{\mathbf{k}}
```

Adding these together gives (where again we define $`\delta_{k_{0}} a_{\mathbf{k}}`$ := 0)

<a id="eq-1"></a>

```math
[ \omega_{\mu \nu} M^{\mu \nu} ,a_{\mathbf{k}} ] = 2 i\omega_{\mu \nu} k^{\mu} \partial_{k_{\nu}} a_{\mathbf{k}} + i\omega_{0 i} \frac{k^{i}}{\omega_{\mathbf{k}}} a_{\mathbf{k}} \qquad \text{(1)}
```

Similarly, one can show that

<a id="eq-2"></a>

```math
[ \omega_{\mu \nu} M^{\mu \nu} ,a_{\mathbf{k}}^{\dagger} ] = 2 i\omega_{\mu \nu} k^{\mu} \partial_{k_{\nu}} a_{\mathbf{k}}^{\dagger} + i\omega_{0 i} \frac{k^{i}}{\omega_{\mathbf{k}}} a_{\mathbf{k}}^{\dagger} \qquad \text{(2)}
```

Finally, we want to show that this generates an infinitesimal Lorentz transformation consistent with (a). From part (a), we have

```math
U_{\Lambda} a_{\mathbf{k}} U^{\dagger} ( \Lambda ) = \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}} , \quad U_{\Lambda} a_{\mathbf{k}}^{\dagger} U^{\dagger} ( \Lambda ) = \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}}^{\dagger}
```

We can expand these for infinitesimal transformations

```math
U_{\Lambda} = e^{\tfrac{i}{2} \omega_{\mu \nu} M^{\mu \nu}} , \quad ( \Lambda k )_{i} = k_{i} + \omega_{i}{}^{\nu} k_{\nu} , \quad \omega_{\Lambda \mathbf{k}} = ( \Lambda k )_{0} |_{k^{0} = \omega_{\mathbf{k}}} = \omega_{\mathbf{k}} - \omega_{0}{}^{\nu} k_{\nu}
```

Substituting these expressions into the ones above yield

```math
a_{\mathbf{k}} + \frac{i}{2} [ \omega_{\mu \nu} M^{\mu \nu} ,a_{\mathbf{k}} ] = \left( 1 - \frac{1}{2 \omega_{\mathbf{k}}} \omega_{0}{}^{\nu} k_{\nu} \right) ( a_{\mathbf{k}} + \omega_{i}{}^{\nu} k_{\nu} \partial_{k_{i}} a_{\mathbf{k}} )
```

```math
\frac{i}{2} [ \omega_{\mu \nu} M^{\mu \nu} ,a_{\mathbf{k}} ] = \left( - \frac{1}{2 \omega_{\mathbf{k}}} \omega_{0}{}^{\nu} k_{\nu} + \omega_{i}{}^{\nu} k_{\nu} \partial_{k_{i}} \right) a_{\mathbf{k}} = - \frac{1}{2} \left( 2 \omega_{\mu \nu} k^{\mu} \partial_{k_{\nu}} + \omega_{0}{}^{\nu} \frac{k_{i}}{\omega_{\mathbf{k}}} \right) a_{\mathbf{k}}
```

Multiplying both sides by $`- 2 i`$ gives precisely (1). Replacing all instances of $`a_{\mathbf{k}}`$ with $`a_{\mathbf{k}}^{\dagger}`$ in this calculation gives (2), as desired. Therefore, $`M^{\mu \nu}`$ generates an infinitesimal Lorentz transformation acting on $`a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger}`$ via commutation.

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 2]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p3" href="pdf/mit8_323_s23_pset_03sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a> <sup>(c) Bonus. Now consider a unitary operator generating finite Lorentz transformations,</sup>

```math
U_{\Lambda} = e^{\tfrac{i}{2} \omega_{\mu \nu} M^{\mu \nu}}
```

where $`\omega_{\mu \nu}`$ are finite constants. Show that

```math
U_{\Lambda} | 0 \rangle = | 0 \rangle
```

i.e. the vacuum is Lorentz invariant. Assuming the Lorentz transformations of $`a_{\mathbf{k}}`$ and $`a_{\mathbf{k}}^{\dagger}`$ in part (a), show that

```math
U_{\Lambda} | k \rangle = | \Lambda k \rangle
```

Note that the expression for $`M^{\mu \nu}`$ in part (b) in terms of ladder operators is already normal ordered, with a lowering operator to the right in each term. Therefore, $`M^{\mu \nu} | 0 \rangle = 0`$ and

```math
U_{\Lambda} | 0 \rangle = \sum_{n \geq 0} \frac{1}{n !} \left( \frac{i}{2} \omega_{\mu \nu} M^{\mu \nu} \right)^{n} | 0 \rangle = 1 | 0 \rangle = | 0 \rangle
```

where in the second equality, only the $`n = 0`$ term does not vanish.

We can also act $`U_{\Lambda}`$ on a momentum eigenstate $`| k \rangle = \sqrt{2 \omega_{\mathbf{k}}} a_{\mathbf{k}}^{\dagger} | 0 \rangle`$:

```math
U_{\Lambda} | k \rangle = \sqrt{2 \omega_{\mathbf{k}}} U_{\Lambda} a_{\mathbf{k}}^{\dagger} U_{\Lambda}^{\dagger} U_{\Lambda} | 0 \rangle = \sqrt{2 \omega_{\mathbf{k}}} \sqrt{\frac{\omega_{\Lambda \mathbf{k}}}{\omega_{\mathbf{k}}}} a_{\Lambda \mathbf{k}} | 0 \rangle = | \Lambda k \rangle
```

as desired. In the second equality we use the result from (a).

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 3]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p4" href="pdf/mit8_323_s23_pset_03sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a>

<a id="question-2"></a>**Question 2: Spatially Localized States of a Scalar Particle (25 points)**<br>
In a quantum field theory there is no natural way to define a position eigenvector $`| \mathbf{x} \rangle`$, as $`\mathbf{x}`$ is now simply a label, not an operator. Also, there is a fundamental conflict: a perfectly localized state in space is not a Lorentz covariant concept, as it picks out a reference frame (we cannot perfectly localize in time at the same time, as simultaneity is relative).

In this problem we will make these abstract statements concrete. Consider states of the form

```math
| \mathbf{r} ,t \rangle_{f} : = \int d^{3} \mathbf{k} f ( \mathbf{k} ) | k \rangle e^{- i \mathbf{k} \cdot \mathbf{r} + i\omega_{\mathbf{k}} t}
```

where $`f ( \mathbf{k} )`$ is a function to be determined, and $`| k \rangle = \sqrt{2 \omega_{\mathbf{k}}} a_{\mathbf{k}}^{\dagger} | 0 \rangle`$ is the 1-particle state of momentum $`\mathbf{k}`$ and energy $`\omega_{\mathbf{k}}`$.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Determine $`f ( \mathbf{k} )`$ by the condition of perfect localization,

```math
{}_{f} \langle \mathbf{r}_{1} ,t | \mathbf{r}_{2} ,t \rangle_{f} = \delta^{( 3 )} ( \mathbf{r}_{1} - \mathbf{r}_{2} )
```

</div>

We compute:

```math
{}_{f} \langle \mathbf{r}_{1} ,t | \mathbf{r}_{2} ,t \rangle_{f} = \int d^{3} \mathbf{k} d^{3} \mathbf{k}^{\prime} f ( \mathbf{k} ) f^{*} ( \mathbf{k}^{\prime} ) \langle k^{\prime} | k \rangle e^{- i ( \mathbf{k} \cdot \mathbf{r}_{1} - \mathbf{k}^{\prime} \cdot \mathbf{r}_{2} ) + it ( \omega_{\mathbf{k}} - \omega_{\mathbf{k} \prime} )}
```

```math
= \int d^{3} \mathbf{k} d^{3} \mathbf{k}^{\prime} f ( \mathbf{k} ) f^{*} ( \mathbf{k}^{\prime} ) e^{- i ( \mathbf{k} \cdot \mathbf{r}_{1} - \mathbf{k}^{\prime} \cdot \mathbf{r}_{2} ) + it ( \omega_{\mathbf{k}} - \omega_{\mathbf{k}^{\prime}} )} 2 \omega_{\mathbf{k}} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )
```

```math
= ( 2 \pi )^{3} \int d^{3} \mathbf{k} 2 \omega_{\mathbf{k}} | f ( \mathbf{k} ) |^{2} e^{- i \mathbf{k} \cdot ( \mathbf{r}_{1} - \mathbf{r}_{2} )}
```

We see that expression is equal to $`\delta^{( 3 )} ( \mathbf{r}_{1} - \mathbf{r}_{2} ) = \int đ`$<sup>3</sup>$`ke^{i \mathbf{k} \cdot ( \mathbf{r}_{1} - \mathbf{r}_{2} )}`$

```math
| f ( \mathbf{k} ) |^{2} = \frac{1}{( 2 \pi )^{6}} \frac{1}{2 \omega_{\mathbf{k}}} , \quad f ( \mathbf{k} ) = \frac{1}{( 2 \pi )^{3} \sqrt{2 \omega_{\mathbf{k}}}}
```

where in going from $`| f |^{2}`$ to $`f`$ the phase is not fixed, but we set it to 1 for simplicity. Therefore, using the notation $`r^{\mu} = ( t, \mathbf{r} )`$ we have

<a id="eq-3"></a>

```math
| \mathbf{r} ,t \rangle = \int đ^{3} k \frac{1}{\sqrt{2 \omega_{\mathbf{k}}}} | k \rangle e^{- ik \cdot r} \qquad \text{(3)}
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>By acting the unitary operator $`U_{\Lambda}`$ for a Lorentz transformation on the result in part (a), show that $`| \mathbf{r} ,t \rangle`$ is not Lorentz invariant, i.e.

```math
U_{\Lambda} | \mathbf{r} ,t \rangle_{f} \neq | \Lambda \mathbf{r} , \Lambda t \rangle_{f}
```

</div>

Proof by contradiction. Suppose that we had $`U_{\Lambda} | \mathbf{r} ,t \rangle_{f} = | \Lambda \mathbf{r} , \Lambda t \rangle_{f}`$. Then,

```math
{}_{f} \langle \Lambda \mathbf{r}_{2} , \Lambda t | \Lambda \mathbf{r}_{1} , \Lambda t \rangle_{f} = {}_{f} \langle \mathbf{r}_{2} ,t | U^{\dagger} U | \mathbf{r}_{1} ,t \rangle_{f} = {}_{f} \langle \mathbf{r}_{2} ,t | \mathbf{r}_{1} ,t \rangle_{f}
```

By part (a), the left-hand side is $`\delta^{( 3 )} ( \Lambda \mathbf{r}_{1} - \Lambda \mathbf{r}_{2} )`$, while the right-hand side is $`\delta^{( 3 )} ( \mathbf{r}_{1} - \mathbf{r}_{2} )`$. One has:

```math
\delta^{( 3 )} ( \Lambda \mathbf{r}_{1} - \Lambda \mathbf{r}_{2} ) = \frac{\omega_{\mathbf{k}}}{\omega_{\Lambda \mathbf{k}}} \delta^{( 3 )} ( \mathbf{r}_{1} - \mathbf{r}_{2} )
```

so clearly the left and right-hand sides cannot be equal for generic $`\Lambda`$ (a boost will change $`\omega_{\mathbf{k}}`$). This gives us our desired contradiction, therefore $`| \mathbf{r} ,t \rangle`$ cannot be Lorentz-invariant.

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 4]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p5" href="pdf/mit8_323_s23_pset_03sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>With $`f ( \mathbf{k} )`$ given by (a), consider the overlap $`C ( \mathbf{r}_{1} - \mathbf{r}_{2} ,t_{1} - t_{2} ) = {}_{f} \langle \mathbf{r}_{2} ,t_{2} | \mathbf{r}_{1} ,t_{1} \rangle_{f}`$. Evaluate $`C ( \mathbf{r} ,t )`$ for a spacelike separation $`| \mathbf{r} | >t`$.

Suppose we interpret $`|_{f} \langle \mathbf{r}_{2} ,t_{2} | \mathbf{r}_{1} ,t_{1} \rangle_{f} |^{2}`$ as the probability for the particle originally at time $`\mathbf{r}_{1}`$ and time $`t_{1}`$ to transition to time $`t_{2}`$. Would the propagation be causal (confined to the forwards light-cone)? Using (3), we immediately have

```math
C ( \mathbf{r}_{1} - \mathbf{r}_{2} ,t_{1} - t_{2} ) = \int đ^{3} \mathbf{k} e^{i \mathbf{k} \cdot ( \mathbf{r}_{2} - \mathbf{r}_{1} )} e^{- i\omega_{\mathbf{k}} ( t_{2} - t_{1} )}
```

</div>

This can be slickly evaluated by writing it as the derivative of a Lorentz-invariant integral:

```math
C ( \mathbf{r}_{1} - \mathbf{r}_{2} ,t_{1} - t_{2} ) = 2 i\partial_{t_{2} - t_{1}} \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{i \mathbf{k} \cdot ( \mathbf{r}_{2} - \mathbf{r}_{1} )} e^{- i\omega_{\mathbf{k}} ( t_{2} - t_{1} )}
```

The integral is now Lorentz-covariant, hence we can evaluate it any frame. We are interested in spacelike-separated points $`( \mathbf{r}_{1} ,t )`$, $`( \mathbf{r}_{2} ,t )`$, hence there exists a Lorentz transformation that makes these points simultaneous, i.e. $`\Lambda t_{1} = \Lambda t_{2}`$. The integral can then be evaluated in spherical coordinates.

```math
\int \frac{đ^{3} k}{2 \omega_{\mathbf{k}}} e^{i \mathbf{k} \cdot ( \mathbf{r}_{2} - \mathbf{r}_{1} )} e^{- i\omega_{\mathbf{k}} ( t_{2} - t_{1} )} = \int \frac{đ^{3} \Lambda \mathbf{k}}{2 \omega_{\Lambda \mathbf{k}}} e^{i \Lambda \mathbf{k} \cdot ( \Lambda \mathbf{r}_{2} - \Lambda \mathbf{r}_{1} )} e^{- i\omega_{\Lambda \mathbf{k}} ( \Lambda t_{2} - \Lambda t_{1} )} = \int \frac{đ^{3} \mathbf{k}^{\prime}}{2 \omega_{\mathbf{k}^{\prime}}} e^{i \mathbf{k}^{\prime} \cdot ( \Lambda \mathbf{r}_{2} - \Lambda \mathbf{r}_{1} )}
```

```math
= \frac{1}{2 ( 2 \pi )^{3}} \int_{0}^{\infty} d | \mathbf{k} | \frac{| \mathbf{k} |^{2}}{\sqrt{| \mathbf{k} |^{2} + m^{2}}} \int_{0}^{\pi} d\phi \int_{0}^{2 \pi} d\theta \sin \theta e^{ik | \mathbf{r}_{1} - \mathbf{r}_{2} | \cos \theta}
```

```math
= \frac{1}{2 ( 2 \pi )^{2}} \int_{0}^{\infty} dk \frac{k^{2}}{\sqrt{k^{2} + m^{2}}} \frac{2 \sin ( k | \mathbf{r}_{2} - \mathbf{r}_{1} | )}{k | \mathbf{r}_{2} - \mathbf{r}_{1} |}
```

```math
= \frac{m}{4 \pi^{2} | \mathbf{r}_{2} - \mathbf{r}_{1} |} K_{1} ( m | \mathbf{r}_{2} - \mathbf{r}_{1} | )
```

where $`K_{1} ( x )`$ is the modified Bessel function of the second kind.

To compute $`C ( \mathbf{r}_{1} - \mathbf{r}_{2} ,t_{1} - t_{2} )`$, we need to take the $`\partial_{t_{1} - t_{2}}`$ on this object. But this is a bit unclear: we have chosen a frame where $`t_{1} = t_{2}`$. To restore the time-dependence of this object, we use the fact that it is a Lorentz-invariant. This means that our integral can only depend on $`| r_{2} - r_{1} | = \sqrt{- ( t_{2} - t_{1} )^{2} + ( \mathbf{r}_{2} - \mathbf{r}_{1} )^{2}}`$ (using the notation $`r = ( \mathbf{r} ,t )`$), which in the specified frame reduces to $`| \mathbf{r}_{1} - \mathbf{r}_{2} |`$. Therefore,

```math
C ( \mathbf{r}_{1} - \mathbf{r}_{2} ,t_{1} - t_{2} ) = 2 i\partial_{t_{2} - t_{1}} \left[ \frac{m}{4 \pi^{2} | r_{2} - r_{1} |} K_{1} ( m | r_{2} - r_{1} | ) \right] = \frac{im^{2}}{2 \pi^{2}} \frac{t_{2} - t_{1}}{( r_{1} - r_{2} )^{2}} K_{2} ( m | r_{2} - r_{1} | )
```

Interpreting $`|_{f} \langle \mathbf{r}_{2} ,t_{2} | \mathbf{r}_{1} ,t_{1} \rangle_{f} |^{2}`$ as a probability, we have:

```math
|f\langle \mathbf{r}_2, t_2 | \mathbf{r}_1, t_1 \rangle_f|^2 = \left| \frac{m^2}{2\pi^2} \frac{t_2 - t_1}{(r_1 - r_2)^2} K_2(m|r_2 - r_1|) \right|^2
```

This is non-zero, meaning that the propagator is non-zero for generic spacelike separated points, i.e. propagation is non-causal.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Compare your resulting state $`| \mathbf{r} ,t \rangle_{f}`$ in part (a) with the state

```math
| x \rangle : = \phi ( x ) | 0 \rangle
```

where $`x = ( \mathbf{x} ,t )`$. Are the states $`| x \rangle`$ perfectly localized? Show that $`| x \rangle`$ is Lorentz covariant, i.e.

```math
U_{\Lambda} | x \rangle = | \Lambda x \rangle
```

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=5" target="_blank" title="This page in the PDF"><sup>[p. 5]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p6" href="pdf/mit8_323_s23_pset_03sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a> <sup>We compute</sup>

```math
| x \rangle = \phi ( x ) | 0 \rangle = \int đ^{3} \mathbf{k} \frac{1}{\sqrt{2 \omega_{\mathbf{k}}}} e^{- ik \cdot x} a_{\mathbf{k}}^{\dagger} | 0 \rangle = \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{- ik \cdot x} | k \rangle
```

</div>

Note that this last expression is written entirely of objects transforming simply under Lorentz transformations. The equal-time overlap is

```math
\langle x | x^{\prime} \rangle = \int đ^{3} \mathbf{k} đ^{3} \mathbf{k}^{\prime} \frac{1}{2 \omega_{\mathbf{k}} 2 \omega_{\mathbf{k}^{\prime}}} e^{ik \cdot x - ik^{\prime} \cdot x} \langle k^{\prime} | k \rangle
```

```math
= \int đ^{3} \mathbf{k} đ^{3} \mathbf{k}^{\prime} \frac{1}{2 \omega_{\mathbf{k}} 2 \omega_{\mathbf{k}^{\prime}}} e^{ik \cdot x - ik^{\prime} \cdot x} 2 \omega_{\mathbf{k}} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} )
```

```math
= \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{- i \mathbf{k} \cdot ( \mathbf{x} - \mathbf{x}^{\prime} )} = \frac{m}{2 \pi^{2} | \mathbf{x} - \mathbf{x}^{\prime} |} K_{1} ( m | \mathbf{x} - \mathbf{x}^{\prime} )
```

The integral in the second last equality has already been performed in part (c). The final expression is not equal to $`\delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} )`$, which would be the result if the states $`| x \rangle`$ were perfectly localized.

Lastly, we check Lorentz invariance.

```math
U_{\Lambda} | x \rangle = \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{- ik \cdot x} U_{\Lambda} | k \rangle = \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{- ik \cdot x} | \Lambda k \rangle = \int \frac{đ^{3} \Lambda \mathbf{k}}{2 \omega_{\Lambda \mathbf{k}}} e^{- i \Lambda k \cdot \Lambda x} | \Lambda k \rangle = | \Lambda x \rangle
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(e) </span>Consider a state

```math
| \Psi \rangle = \int đ^{3} \mathbf{k} h ( \mathbf{k} ) | k \rangle
```

with the corresponding ‘wavefunction’ defined as

```math
\Psi ( x ) = \langle 0 | \phi ( x ) | \Psi ( x ) \rangle
```

Find $`h ( \mathbf{k} )`$ so that at $`t = 0`$, the single-particle wavefunction $`\Psi ( \mathbf{x} )`$ corresponding to $`| \Psi \rangle`$ is a Gaussian wave-packet centered around $`\mathbf{x}_{0}`$, with width $`a`$ and momentum $`\mathbf{p}`$.

</div>

Given $`| \Psi \rangle`$ defined this way, at $`t = 0`$ its wavefunction is given by

```math
\Psi ( \mathbf{x} ) = \langle 0 | \phi ( x ) | \Psi \rangle = \int đ^{3} \mathbf{k} h ( \mathbf{k} ) e^{i \mathbf{k} \cdot \mathbf{x}}
```

This is just a 3D-Fourier transform. Therefore, choosing

```math
h(\mathbf{k}) = (2\pi^{1/2}a)^{3/2}e^{-\frac{a^2}{2}(\mathbf{k} - \mathbf{p})^2}e^{-i\mathbf{k} \cdot \mathbf{x}_0} \qquad \Longrightarrow \qquad \Psi(\mathbf{x}) = \frac{1}{(\pi^{1/2}a)^{3/2}}e^{-\frac{1}{2a^2}(\mathbf{x} - \mathbf{x}_0)^2}e^{i\mathbf{p} \cdot \mathbf{x}}
```

which is a Gaussian centered around $`\mathbf{x}_{0}`$, with width $`a`$ and momentum $`\mathbf{p}`$.

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=6" target="_blank" title="This page in the PDF"><sup>[p. 6]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p7" href="pdf/mit8_323_s23_pset_03sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a>

<a id="question-3"></a>**Question 3: Normal Ordering and Smeared Fields (25 points)**<br>
Consider the free real scalar field theory discussed in lecture.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>First show that

```math
\langle 0 | \phi ( \mathbf{x} ,t ) | 0 \rangle = 0
```

Evaluate the vacuum expectation value

```math
\sigma^{2} : = \langle 0 | \phi^{2} ( \mathbf{x} ,t ) | 0 \rangle
```

Express $`\sigma^{2}`$ as an integral over a single variable, and show that the integral is divergent. This result signifies that the vacuum is not empty! While the expectation value of $`\phi`$ is zero, the fluctuations of $`\phi`$, as measured by $`\sigma^{2}`$, are non-zero, and in fact are infinitely large. This is a reflecton of that a QFT has an infinite number of degrees of freedom.

</div>

The expectation value of $`\phi`$ is

```math
\langle 0 | \phi ( \mathbf{x} ,t ) | 0 \rangle = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \left( \langle 0 | a_{\mathbf{k}} | 0 \rangle e^{ik \cdot x} + \langle 0 | a_{\mathbf{k}}^{\dagger} | 0 \rangle e^{- ik \cdot x} \right) = 0 + 0 = 0
```

Where we have used $`a_{\mathbf{k}} | 0 \rangle = 0`$, and $`\langle 0 | a_{\mathbf{k}}^{\dagger} = 0`$.

The variance of $`\phi`$ has 4 sets of terms when we take the mode expansion, corresponding to combinations of creation/annihilation operators. The only set of terms that does not vanish is $`\langle 0 | a_{\mathbf{k}} a_{\mathbf{k}^{\prime}}^{\dagger} | 0 \rangle`$, hence:

```math
\sigma^{2} = \langle 0 | \phi ( \mathbf{x} ,t ) | 0 \rangle = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \langle 0 | a_{\mathbf{k}} a_{\mathbf{k}^{\prime}}^{\dagger} | 0 \rangle e^{i ( k - k^{\prime} ) \cdot x}
```

```math
= \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) e^{i ( k - k^{\prime} ) \cdot x}
```

```math
= \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} = \frac{4 \pi}{2 ( 2 \pi )^{3}} \int_{0}^{\infty} dk \frac{k^{2}}{k^{2} + m^{2}} = \infty
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>The general philosophy of QFT is to regard operators like $`\phi^{2} ( \mathbf{x} ,t )`$ as ‘bad’ operators. One then can introduce ‘good’ operators which do not suffer divergences, a procedure referred to as renormalization. One way to remove the divergence in part (a) is to introduce normal-ordered operators. The rule of normal ordering is whenever one has products of $`a_{\mathbf{k}}`$’s and $`a_{\mathbf{k}}^{\dagger}`$’s, to move all the $`a_{\mathbf{k}}`$’s to the right of the $`a_{\mathbf{k}}^{\dagger}`$’s. We denote the normal ordered version of an operator $`\mathcal{O}`$ by :$`\mathcal{O}`$:. For example,

```math
: a_{\mathbf{k}_{\mathbf{1}}} a_{\mathbf{k}_{\mathbf{2}}}^{\dagger} a_{\mathbf{k}_{\mathbf{3}}} a_{\mathbf{k}_{\mathbf{4}}}^{\dagger} : = a_{\mathbf{k}_{\mathbf{2}}}^{\dagger} a_{\mathbf{k}_{\mathbf{4}}}^{\dagger} a_{\mathbf{k}_{\mathbf{1}}} a_{\mathbf{k}_{\mathbf{3}}}
```

Express the normal-ordered operator :$`\phi^{2} ( \mathbf{x} ,t )`$: in terms of $`\mathbf{a}_{\mathbf{k}}`$ and $`\mathbf{a}_{\mathbf{k}}^{\dagger}`$. Show $`\langle 0 | : \phi^{2} ( \mathbf{x} ,t ) : | 0 \rangle = 0`$, and

```math
\phi^{2} ( \mathbf{x} ,t ) = : \phi^{2} ( \mathbf{x} ,t ) : + \sigma^{2} 𝟙
```

</div>

The mode expansion for $`\phi^{2} ( \mathbf{x} ,t )`$ is given by

```math
\phi^{2} ( \mathbf{x} ,t ) = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \left( a_{\mathbf{k}} a_{\mathbf{k}} e^{i ( k + k^{\prime} ) \cdot x} + a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}}^{\dagger} e^{- i ( k + k^{\prime} ) \cdot x} + a_{\mathbf{k}} a_{\mathbf{k}}^{\dagger} e^{i ( k - k^{\prime} ) \cdot x} + a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}} e^{- i ( k - k^{\prime} ) \cdot x} \right)
```

Of the 4 sets of terms composing the integrand, only the third is not normal ordered. Therefore,

<!-- pdf2md:fix : \phi^{2} ( \mathbf{x} ,t ) : = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \left( a_{\mathbf{k}} a_{\mathbf{k}} e^{i ( k + k^{\prime} ) \cdot x} + a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}}^{\dagger} e^{- i ( k + k^{\prime} ) \cdot x} + a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}} e^{i ( k - k^{\prime} ) \cdot x} + a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}} e^{- i ( k - k^{\prime} ) \cdot x} \right) -->

```math
: \phi^{2} ( \mathbf{x} ,t ) : = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \left( a_{\mathbf{k}} a_{\mathbf{k}} e^{i ( k + k^{\prime} ) \cdot x} + a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}}^{\dagger} e^{- i ( k + k^{\prime} ) \cdot x} + a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}} e^{i ( k - k^{\prime} ) \cdot x} + a_{\mathbf{k}}^{\dagger} a_{\mathbf{k}} e^{- i ( k - k^{\prime} ) \cdot x} \right)
```

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=7" target="_blank" title="This page in the PDF"><sup>[p. 7]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p8" href="pdf/mit8_323_s23_pset_03sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a>

Observe that each term in this expression has a lowering operator to the right, or a raising operator to the left. Therefore, when acting on the vaccum we have that $`\langle 0 | : \phi^{2} ( \mathbf{x} ,t ) : | 0 \rangle = 0`$.

Lastly we have seem that :$`\phi^{2} ( \mathbf{x} ,t )`$: differs from the original $`\phi^{2} ( \mathbf{x} ,t )`$ by just a single commutator:

```math
\phi^{2} ( \mathbf{x} ,t ) - : \phi^{2} ( \mathbf{x} ,t ) : = \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} [ a_{\mathbf{k}} ,a_{\mathbf{k}^{\prime}}^{\dagger} ] e^{i ( k - k^{\prime} ) \cdot x}
```

```math
= \int \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} ( 2 \pi )^{3} \delta^{( 3 )} ( \mathbf{k} - \mathbf{k}^{\prime} ) e^{i ( k - k^{\prime} ) \cdot x} = \sigma 𝟙
```

where in the last line we quote the result from (a).

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Another way to introduce ‘good’ operators is to consider the ‘smeared’ field

```math
\tilde{\phi}(\mathbf{x},t) := N \int d^3y \phi(\mathbf{y},t) e^{-\frac{1}{a^2}(\mathbf{x}-\mathbf{y})^2}, \qquad N = \frac{1}{\pi^{3/2}a^3}
```

The definition is motivated from the fact that the divergence in part (a) comes from having 2 $`\phi`$’s at the same spacetime point. Here we thus smear $`\phi`$ in a region of radius $`a . N`$ is a normalization factor, chosen so that

```math
\lim_{a \to 0} \tilde{\phi} ( \mathbf{x} ,t ) = \phi ( \mathbf{x} ,t )
```

Show that

```math
\langle 0 | \tilde{\phi} ( \mathbf{x} ,t ) | 0 \rangle = 0
```

Now consider the fluctuations of $`\tilde{\phi}`$,

```math
\tilde{\sigma}^{2} : = \langle 0 | \tilde{\phi}^{2} ( \mathbf{x} ,t ) | 0 \rangle
```

Express $`\tilde{\sigma}^{2}`$ as an integral over a single variable, and show that it is finite.

</div>

We first compute the expectation, using the result from (a) that $`\langle 0 | \phi ( \mathbf{y} ,t ) | 0 \rangle = 0`$.

```math
\langle 0|\tilde{\phi}(\mathbf{x},t)|0\rangle = N \int d^3y e^{-\frac{1}{a^2}(\mathbf{x}-\mathbf{y})^2} \langle 0|\phi(\mathbf{y},t)|0\rangle = 0
```

Next, the variance.

```math
\tilde{\sigma}^{2} : = \langle 0 | \tilde{\phi}^{2} ( \mathbf{x} ,t ) | 0 \rangle = N^{2} \int d^{3} \mathbf{y} d^{3} \mathbf{z} \frac{đ^{3} \mathbf{k}}{\sqrt{2 \omega_{\mathbf{k}}}} \frac{đ^{3} \mathbf{k}^{\prime}}{\sqrt{2 \omega_{\mathbf{k}^{\prime}}}} \langle 0 | a_{\mathbf{k}} a_{\mathbf{k}^{\prime}}^{\dagger} | 0 \rangle e^{- ( \mathbf{x} - \mathbf{y} )^{2} /a^{2}} e^{- ( \mathbf{x} - \mathbf{z} )^{2} /a^{2}} e^{i \mathbf{k} \cdot \mathbf{y} - i \mathbf{k}^{\prime} \cdot \mathbf{z}}
```

```math
= N^{2} \int đ^{3} \mathbf{k} d^{3} \mathbf{y} d^{3} \mathbf{z} \frac{1}{2 \omega_{\mathbf{k}}} e^{- ( \mathbf{x} - \mathbf{y} )^{2} /a^{2}} e^{- ( \mathbf{x} - \mathbf{z} )^{2} /a^{2}} e^{i \mathbf{k} \cdot ( \mathbf{y} - \mathbf{z} )}
```

```math
= \int \frac{đ^{3} \mathbf{k}}{2 \omega_{\mathbf{k}}} e^{- \tfrac{1}{2} a^{2} \mathbf{k}^{\mathbf{2}}} = \frac{4 \pi}{2 ( 2 \pi )^{3}} \int_{0}^{\infty} dk \frac{k^{2}}{\sqrt{k^{2} + m^{2}}} e^{- \tfrac{1}{2} a^{2} k^{2}}
```

This last integral can be evaluated in terms of hypergeometric or Bessel functions. Note to marker: student gets full credit if the integral is not evaluated. We find

```math
\tilde{\sigma}^{2} = \frac{1}{8 a^{2} \pi^{3 / 2}} U \left( \frac{1}{2} , 0 , \frac{a^{2} m^{2}}{2} \right) = \frac{m^{2}}{1 6 \pi^{2}} e^{a^{2} m^{2} / 4} \left( K_{1} ( \tfrac{a^{2} m^{2}}{4} ) - K_{0} ( \tfrac{a^{2} m^{2}}{4} ) \right)
```

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=8" target="_blank" title="This page in the PDF"><sup>[p. 8]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p9" href="pdf/mit8_323_s23_pset_03sol.pdf#page=9" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(d) </span>Without evaluated the integral in part (c), show that in the limits of small and large $`a`$, the leading term in $`\tilde{\sigma}^{2}`$ may be written as

```math
\tilde{\sigma}^{2} \approx \alpha a^{\gamma}
```

Compute $`\alpha`$ and $`\gamma`$ for each of these 2 limits. One should discover that at large $`a`$ the average field approaches a classical variable, whereas at small $`a`$ it is dominated by fluctuations.

</div>

We seek to compute the integral

```math
\tilde{\sigma}^{2} = \frac{1}{4 \pi^{2}} \int_{0}^{\infty} dk \frac{k^{2}}{\sqrt{k^{2} + m^{2}}} e^{- \tfrac{1}{2} a^{2} k^{2}} = \frac{1}{4 \pi^{2} a^{2}} \int_{0}^{\infty} du \frac{u^{2}}{\sqrt{u^{2} + m^{2} a^{2}}} e^{- u^{2} / 2}
```

First we expand for small $`a`$. The prefactor to the exponential can be expanded as:

```math
\frac{u^{2}}{\sqrt{u^{2} + m^{2} a^{2}}} = \frac{u^{2}}{u \left( 1 + \tfrac{m^{2} a^{2}}{2 u^{2}} + \cdots \right)} \approx u
```

Hence, the integral

```math
\tilde{\sigma}^{2} \approx \frac{1}{4 \pi^{2} a^{2}} \int_{0}^{\infty} duue^{- u^{2} / 2} = \frac{1}{4 \pi^{2} a^{2}}
```

For large $`a`$, the prefactor to the exponential can be expanded as:

```math
\frac{u^{2}}{\sqrt{u^{2} + m^{2} a^{2}}} = \frac{u^{2}}{ma \left( 1 + \tfrac{u^{2}}{2 m^{2} a^{2}} + \cdots \right)} \approx \frac{u^{2}}{ma}
```

Hence, the integral

```math
\tilde{\sigma}^{2} \approx \frac{1}{4 \pi^{2} ma^{3}} \int_{0}^{\infty} duu^{2} e^{- u^{2} / 2} = \frac{1}{\sqrt{3 2 \pi^{3}} ma^{3}}
```

We see that $`\tilde{\sigma}^{2} \to \infty`$ for small $`a`$, meaning that the field is dominated by fluctuations. On the other hand, $`\tilde{\sigma}`$<sup>2</sup> $`\to 0`$ for large $`a`$, meaning that the field behaves like a classical variable.

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=9" target="_blank" title="This page in the PDF"><sup>[p. 9]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p10" href="pdf/mit8_323_s23_pset_03sol.pdf#page=10" target="_blank" title="This page in the PDF"><sup>[p. 10]</sup></a>

<a id="question-4"></a>**Question 4: Correlation Functions for a Complex Scalar (15 points)**<br>
Consider a theory of a complex scalar field $`\phi`$ which is invariant under a phase rotation of $`\phi`$. The unitary operator $`U_{\alpha}`$ generating a phase rotation is

```math
U_{\alpha} = e^{- i\alpha Q} , \quad Q = i \int d^{3} x ( \pi_{\phi^{*}} \phi^{*} - \pi_{\phi} \phi )
```

We also assume that the vacuum of the theory is invariant under the phase rotation,

```math
U_{\alpha} | 0 \rangle = | 0 \rangle
```

The theory can be interacting. That is, in this problem, you should not use the mode expansion for $`\phi`$ discussed in lecture, which applies only to a free field theory.

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(a) </span>Show that

```math
U_{\alpha} \phi ( x ) U_{\alpha}^{\dagger} = e^{i\alpha} \phi ( x ) , \quad U_{\alpha} \phi^{*} ( x ) U_{\alpha}^{\dagger} = e^{- i\alpha} \phi^{*} ( x )
```

</div>

First consider the case where $`Q`$ and $`\phi ( x )`$ are evaluated at the same time $`t`$. Using Baker-Campbell-Hausdorff we compute

```math
\begin{aligned} U_{\alpha} \phi ( x ) U_{\alpha}^{\dagger} &= \phi ( x ) + \alpha \int d^{3} x^{\prime} [ - \phi ( x^{\prime} ) \pi_{\phi} ( x^{\prime} ) ,\phi ( x ) ] \\ & \quad + \frac{\alpha^{2}}{2 !} \int d^{3} x^{\prime} d^{3} x^{\prime \prime} [ - \phi ( x^{\prime \prime} ) \pi_{\phi} ( x^{\prime \prime} ) , [ - \phi ( x^{\prime} ) \pi_{\phi} ( x^{\prime} ) ,\phi ( x ) ] ] + \cdots \end{aligned}
```

Note that $`[ - \phi ( x^{\prime} ) \pi_{\phi} ( x^{\prime} ) ,\phi ( x ) ] = i\phi ( x^{\prime} ) \delta^{( 3 )} ( \mathbf{x} - \mathbf{x}^{\prime} )`$, whose $`\int đ`$<sup>3</sup>$`\mathbf{x}`$-integral yields $`i\phi ( x )`$. Therefore, doing this process $`n`$ times for the $`n`$-th order term yields $`i^{n} \phi ( x )`$, and

```math
U_{\alpha} \phi ( x ) U_{\alpha}^{\dagger} = \left( 1 + i\alpha + \cdots + \frac{( i\alpha )^{n}}{n !} + \cdots \right) \phi ( x ) = e^{i\alpha} \phi ( x )
```

If instead, $`Q`$ is computed at some time $`t^{\prime} = x^{\prime 0}`$ which is different from $`t = x^{0}`$, we can time-evolve $`\phi ( x )`$ to the timeslice $`t^{\prime}`$, and use that $`[ H,Q ] = 0`$:

```math
U_{\alpha} \phi ( \mathbf{x} ,t ) U_{\alpha}^{\dagger} = e^{- i\alpha Q ( t^{\prime} )} e^{iH ( t - t^{\prime} )} \phi ( \mathbf{x} ,t^{\prime} ) e^{- iH ( t - t^{\prime} )} e^{i\alpha Q ( t^{\prime} )}
```

```math
= e^{iH ( t - t^{\prime} )} e^{- i\alpha Q ( t^{\prime} )} \phi ( \mathbf{x} ,t^{\prime} ) e^{i\alpha Q ( t^{\prime} )} e^{- iH ( t - t^{\prime} )}
```

```math
= e^{iH ( t - t^{\prime} )} e^{i\alpha} \phi ( \mathbf{x} ,t^{\prime} ) e^{- iH ( t - t^{\prime} )} = e^{i\alpha} \phi ( \mathbf{x} ,t )
```

where in the 3rd equality we quote the result we have just shown above.

An almost identical calculation yields

```math
U_{\alpha} \phi^{*} ( x ) U_{\alpha}^{\dagger} = e^{- i\alpha} \phi ( x )
```

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(b) </span>Show that

```math
\langle 0 | \phi ( x ) \phi ( x^{\prime} ) | 0 \rangle = 0
```

</div>

Using the result of part (a), along with the invariance of the vacuum, we have

```math
\langle 0 | \phi ( x ) \phi ( x^{\prime} ) | 0 \rangle = \langle U_{\alpha} 0 | \phi ( x ) U_{\alpha}^{\dagger} U_{\alpha} \phi ( x^{\prime} ) U_{\alpha}^{\dagger} | 0 \rangle = e^{2 i\alpha} \langle 0 | \phi ( x ) \phi ( x^{\prime} ) | 0 \rangle
```

If we choose $`\alpha`$ not a multiple of 2$`\pi`$, then the equality is not satisfied unless $`\langle 0 | \phi ( x ) \phi ( x^{\prime} ) | 0 \rangle = 0`$.

<div align="right"><a href="pdf/mit8_323_s23_pset_03sol.pdf#page=10" target="_blank" title="This page in the PDF"><sup>[p. 10]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p11" href="pdf/mit8_323_s23_pset_03sol.pdf#page=11" target="_blank" title="This page in the PDF"><sup>[p. 11]</sup></a>

<div class="item" style="clear:both;padding-left:1.8em">

<span style="display:inline-block;white-space:nowrap;width:1.8em;margin-left:-1.8em">(c) </span>Now consider a general $`n`$-point function of products of $`\phi`$’s and $`\phi^{*}`$’s inserted at different spacetime points between the vacuum, i.e

```math
\langle 0 | \phi ( x_{1} ) \cdots \phi^{*} ( x_{i} ) \cdots \phi ( x_{n} ) | 0 \rangle
```

Show that this vanishes whenever the numbers of $`\phi`$’s and $`\phi^{*}`$’s are not the same.

</div>

Consider a general $`n`$-point function with $`M`$ instances of $`\phi`$ and $`N`$ instances of $`\phi^{*}`$’, with $`n = M + N`$. Similarly to (b), we have

```math
\langle 0 | \phi ( x_{1} ) \cdots \phi^{*} ( x_{i} ) \cdots \phi_{n} ( x_{n} ) | 0 \rangle = \langle 0 | U_{\alpha} \phi ( x_{1} ) U_{\alpha}^{\dagger} U_{\alpha} \cdots U_{\alpha}^{\dagger} U_{\alpha} \phi^{*} ( x_{i} ) U_{\alpha}^{\dagger} U_{\alpha} \cdots U_{\alpha}^{\dagger} U_{\alpha} \phi_{(} x_{n} ) U_{\alpha}^{\dagger} | 0 \rangle
```

```math
= e^{i ( M - N ) \alpha} \langle 0 | \phi ( x_{1} ) \cdots \phi^{*} ( x_{i} ) \cdots \phi ( x_{n} ) | 0 \rangle
```

By picking again $`\alpha`$ arbitrary (e.g. irrational), we see that the equality is not satisfied for $`M \neq N`$ unless $`\langle 0 | \phi ( x_{1} ) \cdots \phi^{*} ( x_{i} ) \cdots \phi ( x_{n} ) | 0 \rangle = 0`$.

That is, the $`n`$-point function may only be non-vanishing is the numbers of $`\phi`$’s and $`\phi^{*}`$’s are the same.


---

[← Problem Set 3](43-problem-set-3.md) · [Contents](00-contents.md) · [Problem Set 4 →](45-problem-set-4.md)
