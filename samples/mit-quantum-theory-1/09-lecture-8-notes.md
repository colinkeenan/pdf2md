[← Lecture 7 Notes](08-lecture-7-notes.md) · [Contents](00-contents.md) · [Lecture 9 Notes →](10-lecture-9-notes.md)

---

# Lecture 8 Notes

<a id="00-front-matter"></a>

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p40" href="pdf/MIT8_321F17_lec8.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 40]</sup></a> <sup>Lecture 8 8.321 Quantum Theory I, Fall 2017</sup>


## <a id="s-lecture-8-oct-2-2017"></a>Lecture 8 (Oct. 2, 2017)

<a id="01-8-1-general-time-dependent-hamiltonians"></a>

## 8.1 General Time Dependent Hamiltonians

The Schrödinger equation dictates that quantum states evolve in time according to

<a id="eq-8.1"></a>

```math
i \hbar \frac{d}{d t} | \psi ( t ) \rangle = H ( t ) | \psi ( t ) \rangle . \qquad \text{(8.1)}
```

In the last class, we saw that if the Hamiltonian is independent of time, $`H ( t ) = H`$, then we can solve this differential equation as

<a id="eq-8.2"></a>

```math
| \psi ( t ) \rangle = e^{- iHt/ \hbar} | \psi ( 0 ) \rangle . \qquad \text{(8.2)}
```

We are now interested in what happens if $`H`$ has explicit time dependence.

We can always expand an infinitesimal time-evolution operator as

<a id="eq-8.3"></a>

```math
U(t + dt, t) = 1 - \frac{i}{\hbar}H(t) dt + ((dt)^2). \qquad \text{(8.3)}
```

From the composition rule for time evolution, we then have

<a id="eq-8.4"></a>

```math
\begin{aligned} U ( t + d t,t_{0} ) &= U ( t + d t,t ) U ( t,t_{0} ) \\ &= \left( 1 - \frac{i}{\hbar} H ( t ) d t \right) U ( t,t_{0} ) . \end{aligned} \qquad \text{(8.4)}
```

We can rearrange this to give

<a id="eq-8.5"></a>

```math
U ( t + d t,t_{0} ) - U ( t,t_{0} ) = - \frac{i}{\hbar} H ( t ) d tU ( t,t_{0} ) . \qquad \text{(8.5)}
```

Dividing both sides by d$`t/i \hbar`$ and taking the limit d$`t \to 0`$, this becomes

<a id="eq-8.6"></a>

```math
i \hbar \frac{d U ( t,t_{0} )}{d t} = H ( t ) U ( t,t_{0} ) . \qquad \text{(8.6)}
```

We now discuss solutions to Eq. ([8.6](#eq-8.6)) in several cases:

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">1. </span>If $`H ( t ) = H`$, this result reduces to our previous result,

<a id="eq-8.7"></a>

```math
U ( t,t_{0} ) = e^{- iH ( t - t_{0} ) / \hbar} . \qquad \text{(8.7)}
```

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">2. </span>If $`[ H ( t ) ,H ( t^{\prime} ) ] = 0`$ for all $`t,t^{\prime}`$, then we can simultaneously diagonalize the Hamiltonian at all times, meaning we can choose a basis of states that are eigenstates of $`H ( t )`$ for all time (the associated eigenvalues may change as a function of time). We then have

<a id="eq-8.8"></a>

```math
U ( t,t_{0} ) = \exp \left( - \frac{i}{\hbar} \int_{t_{0}}^{t} d t^{\prime} H \left( t^{\prime} \right) \right) . \qquad \text{(8.8)}
```

We can check that this is the correct expression by going to the diagonal basis of $`H ( t )`$ and considering the action of $`U ( t,t_{0} )`$ in this basis, or by differentiating the right-hand side to see that it satisfies Eq. ([8.6](#eq-8.6)).

<div align="right"><a href="pdf/MIT8_321F17_lec8.pdf#page=1" target="_blank" title="This page in the PDF"><sup>[p. 40]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p41" href="pdf/MIT8_321F17_lec8.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 41]</sup></a> <sup>Lecture 8 8.321 Quantum Theory I, Fall 2017</sup>

</div>

<div class="item" style="clear:both;padding-left:1.3em">

<span style="display:inline-block;white-space:nowrap;width:1.3em;margin-left:-1.3em">3. </span>In the most general case, $`[ H ( t ) ,H ( t^{\prime} ) ] \neq 0`$. An example is a spin-$`\frac{1}{2}`$ particle in a magnetic field that changes orientation as a function of time. What can we say in this case?

We know that the Hamiltonian completely defines the time evolution for an infinitesimal time step, and we know that we can build up finite time evolution from infinitesimal time evolution using the composition law. We discretize time into $`N`$ steps,

<a id="eq-8.9"></a>

```math
t_{0} <t_{1} <t_{2} < \cdots <t_{N - 1} <t, \qquad \text{(8.9)}
```

with

<a id="eq-8.10"></a>

```math
\Delta t = t_{i + 1} - t_{i} = \frac{t - t_{0}}{N} . \qquad \text{(8.10)}
```

We could choose each time interval to have a different length, but the ultimate result will not be affected by our choice.

We take $`N`$ large, so that $`\Delta t`$ is small. Then,

<a id="eq-8.11"></a>

```math
U ( t_{i + 1} ,t_{i} ) = 1 - \frac{i}{\hbar} H ( t_{i} ) \Delta t + O \left( ( \Delta t )^{2} \right) . \qquad \text{(8.11)}
```

If we are ignoring terms of order $`( \Delta t )^{2}`$, then we can write

<a id="eq-8.12"></a>

```math
U ( t_{i + 1} ,t_{i} ) \approx e^{- iH ( t_{i} ) \Delta t/ \hbar} . \qquad \text{(8.12)}
```

We then build up the finite time-evolution operator as

<a id="eq-8.13"></a>

```math
U ( t,t_{0} ) = U ( t,t_{N - 1} ) U ( t_{N - 1} ,t_{N - 2} ) \cdots U ( t_{i + 1} ,t_{i} ) \cdots U ( t_{1} ,t_{0} ) = \prod_{i = 0}^{N - 1} U ( t_{i + 1} ,t_{i} ) . \qquad \text{(8.13)}
```

Note that the ordering of these operators is crucial, because these operators do not commute. We must ensure that the operators are ordered so that later times are to the left. This prescription for ordering of the operators is called _time ordering_, and the right-hand side of Eq. ([8.13](#eq-8.13)) is called a _time-ordered product_.

We want to take the limit $`N \to \infty , \Delta t \to 0`$ with $`N \Delta t`$ held fixed. Note that every term in the product Eq. ([8.13](#eq-8.13)) is an exponential, and so we may be tempted to write the product as the exponential of a sum of operators. We cannot do this, strictly speaking, because the operators do not commute. However, we can invent notation, and formally write

<a id="eq-8.14"></a>

```math
U ( t,t_{0} ) = T \left[ \exp \left( - \frac{i}{\hbar} \int_{t_{0}}^{t} d t^{\prime} H \left( t^{\prime} \right) \right) \right] . \qquad \text{(8.14)}
```

This is called a _time-ordered exponential_, and is defined to be the product in Eq. ([8.13](#eq-8.13)) in the limit $`N \to \infty , \Delta t \to 0`$ with $`N \Delta t`$ held constant. The operator T is called the _time-ordering operator_; it reorders the operators in its argument so that they are time-ordered (disregarding commutation rules when moving the operators around). What guarantees that this limit is well-defined and exists? This is guaranteed because the operator $`U ( t,t_{0} )`$ is well-defined, and can be written as a composition of infinitesimal time evolution operators for any partition of the time interval $`[ t_{0} ,t ]`$.

An alternate approach is to solve Eq. ([8.6](#eq-8.6)) as a formal power series. We can integrate Eq. ([8.6](#eq-8.6)) to reach

<a id="eq-8.15"></a>

```math
\int_{t_{0}}^{t} d t^{\prime} \frac{d}{d t} \left( U \left( t^{\prime} ,t_{0} \right) \right) = - \frac{i}{\hbar} \int_{t_{0}}^{t} d t^{\prime} H \left( t^{\prime} \right) U \left( t^{\prime} ,t_{0} \right) . \qquad \text{(8.15)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec8.pdf#page=2" target="_blank" title="This page in the PDF"><sup>[p. 41]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p42" href="pdf/MIT8_321F17_lec8.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 42]</sup></a> <sup>Lecture 8 8.321 Quantum Theory I, Fall 2017</sup>

If we carry out the integration on the left-hand side, we find

<a id="eq-8.16"></a>

```math
\int_{t_{0}}^{t} d t^{\prime} \frac{d}{d t} \left( U \left( t^{\prime} ,t_{0} \right) \right) = U ( t,t_{0} ) - U ( t_{0} ,t_{0} ) = U ( t,t_{0} ) - 1 . \qquad \text{(8.16)}
```

Subtracting the 1 to the right-hand side of Eq. ([8.15](#eq-8.15)), we have

<a id="eq-8.17"></a>

```math
U ( t,t_{0} ) = 1 - \frac{i}{\hbar} \int_{t_{0}}^{t} d t^{\prime} H \left( t^{\prime} \right) U \left( t^{\prime} , t_{0} \right) . \qquad \text{(8.17)}
```

This is an expression in terms of the Hamiltonian and time-evolution operator at times $`t^{\prime}`$ with $`t^{\prime} \leq t`$. We can similarly write

<a id="eq-8.18"></a>

```math
U \left( t^{\prime} ,t_{0} \right) = 1 - \frac{i}{\hbar} \int_{t_{0}}^{t^{\prime}} d t^{\prime \prime} H \left( t^{\prime \prime} \right) U \left( t^{\prime \prime} ,t_{0} \right) , \qquad \text{(8.18)}
```

where the integrand is evaluated at values $`t^{\prime \prime} \leq t^{\prime}`$. We can carry this process out an infinite number of times and compose the results to give

<a id="eq-8.19"></a>

```math
\begin{aligned} U ( t,t_{0} ) &= 1 - \frac{i}{\hbar} \int_{t_{0}}^{t} d t^{\prime} H \left( t^{\prime} \right) + \left( - \frac{i}{\hbar} \right)^{2} \int_{t_{0}}^{t} d t^{\prime} \int_{t_{0}}^{t^{\prime}} H \left( t^{\prime} \right) H \left( t^{\prime \prime} \right) + \cdots \\ & \quad + \left( - \frac{i}{\hbar} \right)^{n} \int_{t_{0}}^{t} d t_{1} \int_{t_{0}}^{t_{1}} d t_{2} \cdots \int_{t_{0}}^{t_{n - 1}} d t_{n} H ( t_{1} ) \cdots H ( t_{n} ) + \cdots . \end{aligned} \qquad \text{(8.19)}
```

Note that the operators in each integrand are time-ordered. This observation allows us to write Eq. ([8.19](#eq-8.19)) in such a way that the limits of integration are not so complicated, using

<a id="eq-8.20"></a>

```math
\int_{t_0}^t dt' \int_{t_0}^{t'} dt'' \ H(t')H(t'') = \frac{1}{2} \int_{t_0}^t \int_{t_0}^t \ T[H(t')H(t'')]. \qquad \text{(8.20)}
```

The factor of $`\frac{1}{2}`$ here deals with overcounting. If we rewrite each term in Eq. ([8.19](#eq-8.19)) in a similar way, there will be a factor of $`\frac{1}{n !}`$ on the $`n`$th term to deal with overcounting. We then have

<a id="eq-8.21"></a>

```math
U(t,t_0) = 1 - \frac{i}{\hbar} \int_{t_0}^t dt_1 \ H(t_1) + \cdots + \frac{1}{n!} \left( -\frac{i}{\hbar} \right)^n \int_{t_0}^t dt_1 \int_{t_0}^t dt_2 \cdots \int_{t_0}^t dt_n \ T[H(t_1) \cdots H(t_n)] + \cdots \qquad \text{(8.21)}
```

This series is known as the _Dyson series_. This looks like the series expansion of an exponential, with each term time-ordered. Thus, we have reproduced Eq. ([8.14](#eq-8.14)) with a different approach,

<a id="eq-8.22"></a>

```math
U ( t,t_{0} ) = T \left[ \exp \left( - \frac{i}{\hbar} \int_{t_{0}}^{t} d t^{\prime} H \left( t^{\prime} \right) \right) \right] . \qquad \text{(8.22)}
```

</div>

<a id="02-8-2-interaction-picture"></a>

## 8.2 Interaction Picture

We have seen the Schrödinger picture and the Heisenberg picture; now we will discuss a third picture, due to Dirac, called the _interaction picture_. This is a mixed picture that is useful when we can write the Hamiltonian in the form

<a id="eq-8.23"></a>

```math
H ( t ) = H_{0} ( t ) + V ( t ) , \qquad \text{(8.23)}
```

<div align="right"><a href="pdf/MIT8_321F17_lec8.pdf#page=3" target="_blank" title="This page in the PDF"><sup>[p. 42]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p43" href="pdf/MIT8_321F17_lec8.pdf#page=4" target="_blank" title="This page in the PDF"><sup>[p. 43]</sup></a> <sup>Lecture 8 8.321 Quantum Theory I, Fall 2017</sup>

where we have a very good understanding of the dynamics under the Hamiltonian $`H_{0} ( t )`$, and we think of $`V ( t )`$ as a small perturbation to the system described by $`H_{0} ( t )`$.

In the interaction picture, we remove the evolution due to $`H_{0}`$ from the state by writing

<a id="eq-8.24"></a>

```math
| \psi_{I} ( t ) \rangle = U_{0}^{- 1} ( t ) | \psi_{S} ( t ) \rangle , \qquad \text{(8.24)}
```

with $`U_{0} ( t )`$ the time-evolution operator generated by $`H_{0}`$. Contrast this with the expression in the Heisenberg picture, where the states were defined as

<a id="eq-8.25"></a>

```math
| \psi_{H} ( t ) \rangle = U^{- 1} ( t ) | \psi_{S} ( t ) \rangle , \qquad \text{(8.25)}
```

The state $`| \psi_{I} ( t ) \rangle`$ evolves in time according to

<a id="eq-8.26"></a>

```math
i \hbar \frac{d}{d t} | \psi_{I} ( t ) \rangle = V_{I} ( t ) | \psi_{I} ( t ) \rangle , \qquad \text{(8.26)}
```

where

<a id="eq-8.27"></a>

```math
V_{I} ( t ) = U_{0}^{- 1} ( t ) V ( t ) U_{0} ( t ) . \qquad \text{(8.27)}
```

Operators in the interaction picture evolve according to

<a id="eq-8.28"></a>

```math
A_{I} ( t ) = U_{0}^{- 1} ( t ) AU_{0} ( t ) . \qquad \text{(8.28)}
```

The interaction picture is useful when we fully understand the dynamics of $`H_{0}`$, and $`V`$ is a weak probe. We can then use this approach to determine how quickly our system absorbs energy from the weak probe. In the interaction picture, we are hiding the time evolution due to the system we understand, so that we only see the time evolution coming from the unknown part of the system. We can now derive the equation of motion for the time-evolution operator in the interaction picture. We define

<a id="eq-8.29"></a>

```math
U ( t ) : = U_{0} ( t ) U_{I} ( t ) , \qquad \text{(8.29)}
```

where $`U_{I} ( t )`$ captures the time-evolution due to the perturbation. We know that the time-evolution operator must satisfy

<a id="eq-8.30"></a>

```math
i \hbar \frac{d}{d t} U ( t ) = ( H_{0} + V ) U ( t ) . \qquad \text{(8.30)}
```

By definition, $`U_{0} ( t )`$ is the time-evolution operator in the system with Hamiltonian $`H_{0} ( t )`$, so it satisfies

<a id="eq-8.31"></a>

```math
i \hbar \frac{d}{d t} U_{0} ( t ) = H_{0} U_{0} ( t ) . \qquad \text{(8.31)}
```

We compute

<a id="eq-8.32"></a>

```math
i \hbar \frac{d}{d t} U ( t ) = i \hbar \frac{d}{d t} ( U_{0} U_{I} ) = i \hbar \left( \frac{d U_{0}}{d t} U_{I} + U_{0} \frac{d U_{I}}{d t} \right) . \qquad \text{(8.32)}
```

Using Eq. ([8.31](#eq-8.31)) on the first term of the right-hand side yields

<a id="eq-8.33"></a>

```math
i \hbar \frac{d}{d t} U ( t ) = H_{0} U_{0} U_{I} + i \hbar U_{0} \frac{d U_{I}}{d t} = H_{0} U + i \hbar U_{0} \frac{d U_{I}}{d t} . \qquad \text{(8.33)}
```

On the other hand, from Eq. ([8.30](#eq-8.30)), we have

<a id="eq-8.34"></a>

```math
i \hbar \frac{d}{d t} U ( t ) = H_{0} U + VU. \qquad \text{(8.34)}
```

Thus,

<a id="eq-8.35"></a>

```math
i \hbar U_{0} \frac{d U_{I}}{d t} = VU = VU_{0} U_{I} , \qquad \text{(8.35)}
```

which gives us

<a id="eq-8.36"></a>

```math
i \hbar \frac{d U_{I}}{d t} = U_{0}^{- 1} VU_{0} U_{I} = V_{I} ( t ) U_{I} ( t ) . \qquad \text{(8.36)}
```


---

[← Lecture 7 Notes](08-lecture-7-notes.md) · [Contents](00-contents.md) · [Lecture 9 Notes →](10-lecture-9-notes.md)
