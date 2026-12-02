[← Scattering Problems and Born Approximation](03-scattering-problems-and-born-approximation.md) · [Examples of Quantized Field Theories →](05-examples-of-quantized-field-theories.md)

---

<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p32" href="book.pdf#page=38" target="_blank" title="This page in the PDF"><sup>[p. 32]</sup></a>

# Field Theory

Before we can begin on the program of constructing our quantum theory of fields, we must make some remarks about Classical Field Theory.

## <a id="s-classical-relativistic-field-theory"></a>Classical Relativistic Field Theory

We take a field with components (vector, spinor etc.) labeled by a suffix $`\alpha`$. Let

<a id="eq-155"></a>

```math
\phi_{\mu}^{\alpha} = \frac{\partial \phi^{\alpha}}{\partial x_{\mu}} \qquad \text{(155)}
```

The theory is fully described by an invariant function of position called the <a id="ix-166">Lagrangian Density</a>,

<a id="eq-156"></a>

```math
\mathscr{L} = \mathscr{L} \left( \phi^{\alpha} ( x ) ,\phi_{\mu}^{\alpha} ( x ) \right) , \qquad \text{(156)}
```

a function of $`\phi^{\alpha}`$ and its _first_ derivatives at the point $`x`$. The behaviour of the field is fixed by the <a id="ix-0"><em>Action</em></a> _Principle_. If $`\Omega`$ is any finite or infinite region of space-time, then

<a id="eq-157"></a>

```math
I ( \Omega ) = \frac{1}{c} \int_{\Omega} \mathscr{L} d^{4} x \qquad \text{(157)}
```

is stationary for the physically possible fields $`\phi^{\alpha}`$. Thus the variation $`\varphi^{\alpha} \to \phi^{\alpha} + \delta \phi^{\alpha}`$ produces no change in $`I`$ to first order in $`\delta \phi^{\alpha}`$, if $`\delta \phi^{\alpha}`$ is an arbitrary variation equal to zero on the boundary of $`\Omega`$.

It is always assumed that $`\mathscr{L}`$ is at most quadratic in the $`\phi_{\mu}^{\alpha}`$ and is in various other respects a well-behaved function.

Let $`\Sigma`$ be the boundary of $`\Omega`$, and $`d\sigma`$ an element of 3–dimensional volume on $`\Sigma , n_{\mu}`$ the outward unit vector normal to $`d\sigma`$, and

<a id="eq-158"></a>

```math
\begin{aligned} d\sigma_{\mu} &= n_{\mu} d\sigma , \sum_{\mu} n_{\mu}^{2} = - 1 \quad \mu = 1 , 2 , 3 , 4 \quad x_{0} = ct \\ d\sigma_{\mu} &= ( dx_{2} dx_{3} dx_{0} ,dx_{1} dx_{3} dx_{0} ,dx_{1} dx_{2} dx_{0} , - idx_{1} dx_{2} dx_{3} ) \end{aligned} \qquad \text{(158)}
```

Then

<a id="eq-159"></a>

```math
\begin{aligned} c\delta I ( \Omega ) &= \int_{\Omega} \sum_{\alpha} \left( \frac{\partial \mathscr{L}}{\partial \phi^{\alpha}} \delta \phi^{\alpha} + \sum_{\mu} \frac{\partial \mathscr{L}}{\partial \phi_{\mu}^{\alpha}} \delta \phi_{\mu}^{\alpha} \right) d^{4} x \\ &= \int_{\Omega} \sum_{\alpha} \left\{ \frac{\partial \mathscr{L}}{\partial \phi^{\alpha}} - \sum_{\mu} \frac{\partial}{\partial x_{\mu}} \left( \frac{\partial \mathscr{L}}{\partial \phi_{\mu}^{\alpha}} \right) \right\} \delta \phi^{\alpha} d^{4} x + \int_{\Sigma} \sum_{\alpha ,\mu} n_{\mu} \frac{\partial \mathscr{L}}{\partial \phi_{\mu}^{\alpha}} \delta \phi^{\alpha} d\sigma \end{aligned} \qquad \text{(159)}
```

So the principle of action gives the field equations

<a id="eq-160"></a>

```math
\frac{\partial \mathscr{L}}{\partial \phi^{\alpha}} - \sum_{\mu} \frac{\partial}{\partial x_{\mu}} \left( \frac{\partial \mathscr{L}}{\partial \phi_{\mu}^{\alpha}} \right) = 0 \qquad \text{(160)}
```

<div align="right"><a href="book.pdf#page=38" target="_blank" title="This page in the PDF"><sup>[p. 32]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p33" href="book.pdf#page=39" target="_blank" title="This page in the PDF"><sup>[p. 33]</sup></a> <sup>FIELD THEORY</sup>

defining the motion of the fields.

The quantity

<a id="eq-161"></a>

```math
\pi_{\alpha} = \frac{1}{c} \sum_{\mu} n_{\mu} \frac{\partial \mathscr{L}}{\partial \phi_{\mu}^{\alpha}} \qquad \text{(161)}
```

is the momentum conjugate to $`\phi^{\alpha}`$, defined at $`x`$ and with respect to the surface $`\Sigma`$.

A more general type of variation is made by varying not only the $`\phi^{\alpha}`$ but also the boundary of $`\Omega`$, each point $`x_{\mu}`$ being moved to the position $`( x_{\mu} + \delta x_{\mu} )`$ where $`\delta x_{\mu}`$ is either constant or may vary over the surface. Writing $`{}_{N} \phi^{\alpha}`$ for the new $`\phi^{\alpha}`$ and $`{}_{O} \phi^{\alpha}`$ for the old one, we have

<a id="eq-162"></a>

```math
\begin{aligned} \delta \phi^{\alpha} ( x ) &= {}_{N} \phi^{\alpha} ( x + \delta x ) - {}_{O} \phi^{\alpha} ( x ) \\ {}_{O} \phi^{\alpha} ( x + \delta x ) &= {}_{O} \phi^{\alpha} ( x ) + \sum_{\mu} \delta x_{\mu O} \phi_{\mu}^{\alpha} ( x ) \\ \Delta \phi^{\alpha} ( x ) &= {}_{N} \phi^{\alpha} ( x ) - {}_{O} \phi^{\alpha} ( x ) \end{aligned} \qquad \text{(162)}
```

Therefore under the joint variation

```math
c\delta I ( \Omega ) = \int_{\Omega_{N}} \mathscr{L} \left( {}_{N} \phi^{\alpha} ( x ) , {}_{N} \phi_{\mu}^{\alpha} ( x ) \right) d^{4} x - \int_{\Omega_{O}} \mathscr{L} \left( {}_{O} \phi^{\alpha} ( x ) , {}_{O} \phi_{\mu}^{\alpha} ( x ) \right) d^{4} x
```

```math
= \left\{ \int_{\Omega_{N}} - \int_{\Omega_{O}} \right\} \mathscr{L} \left( {}_{N} \phi^{\alpha} ( x ) , {}_{N} \phi_{\mu}^{\alpha} ( x ) \right) d^{4} x - \int_{\Omega_{O}} \left\{ \mathscr{L} \left( {}_{N} \phi^{\alpha} ( x ) , {}_{N} \phi_{\mu}^{\alpha} ( x ) \right) - \mathscr{L} \left( {}_{O} \phi^{\alpha} ( x ) , {}_{O} \phi_{\mu}^{\alpha} ( x ) \right) \right\} d^{4} x
```

```math
= \int_{\Sigma} \sum_{\alpha ,\mu} n_{\mu} \delta x_{\mu} \mathscr{L} \left( {}_{N} \phi^{\alpha} ( x ) , {}_{N} \phi_{\mu}^{\alpha} ( x ) \right) d\sigma + c \int_{\Sigma} \sum_{\alpha} \pi_{\alpha} ( x ) \Delta \phi^{\alpha} ( x ) d\sigma
```

the latter being true by (159) if we assume (160).

Now since by (162)

```math
\delta \phi^{\alpha} ( x ) = {}_{N} \phi^{\alpha} ( x ) + \sum_{\mu} \delta x_{\mu N} \phi_{\mu}^{\alpha} ( x ) - {}_{O} \phi^{\alpha} ( x ) = \Delta \phi^{\alpha} + \sum_{\mu} \delta x_{\mu N} \phi_{\mu}^{\alpha} ( x )
```

hence we get finally

<a id="eq-163"></a>

```math
\delta I ( \Omega ) = \int_{\Omega} \sum_{\alpha ,\mu} \left\{ \pi_{\alpha} \delta \phi^{\alpha} + \left( \frac{1}{c} n_{\mu} \mathscr{L} - \phi_{\mu}^{\alpha} \pi^{\alpha} \right) \delta x_{\mu} \right\} d\sigma \qquad \text{(163)}
```

with all the new quantities on the RHS.

In the case which is physically of importance, the actual motion is fixed uniquely by specifying the values of the $`\phi^{\alpha}`$ everywhere on two space-time surfaces $`\sigma_{2}`$ and $`\sigma_{1}`$ which are the past and future boundaries of the volume $`\Omega`$. A space-like surface is one on which every two points are outside each other’s light-cones, so that the fields can be fixed independently at every point.

Special case of non-relativistic theory, both $`\sigma_{1}`$ and $`\sigma_{2}`$ are just space at the time $`t_{1}`$ and $`t_{2}`$, and $`\delta x_{\mu}`$ is $`ic`$ times a displacement of the time by $`\delta t_{1}`$ and $`\delta t_{2}`$. Then we may write $`n_{\mu} = ( 0 , 0 , 0 ,i ) , \pi_{\alpha} = \partial \mathscr{L} /\partial \dot{\phi}^{\alpha}`$, and then for the <a id="ix-147">Hamiltonian</a>

<a id="eq-164"></a>

```math
H = \int d\tau \left( \sum_{\alpha} \pi_{\alpha} \dot{\phi}^{\alpha} - \mathscr{L} \right) \qquad \text{(164)}
```

and thus

<a id="eq-165"></a>

```math
\delta I ( \Omega ) = \int d\tau \sum_{\alpha} \{ ( \pi_{\alpha} \delta \phi^{\alpha} ) ( t_{1} ) - ( \pi_{\alpha} \delta \phi^{\alpha} ) ( t_{2} ) \}-\{ H ( t_{1} ) \delta t_{1} - H ( t_{2} ) \delta t_{2} \} \qquad \text{(165)}
```

The essential feature of this classical theory is that the <a id="ix-1">Action</a> Principle is stated only for variations vanishing on the boundary of $`\Omega`$. From this one can _deduce_ as in (163) and (165) the effect on $`I ( \Omega )`$ of variations not vanishing on the boundary. This is possible because each state of motion is defined by fixing _as many_ field quantities as can be fixed independently, (e.g. all the fields on two space-like surfaces or all<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="book.pdf#page=39" target="_blank" title="This page in the PDF"><sup>[p. 33]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p34" href="book.pdf#page=40" target="_blank" title="This page in the PDF"><sup>[p. 34]</sup></a> <sup>FIELD THEORY</sup></span> the fields and their time-derivatives on one surface) and then the whole past and future of the motion is determined by the <a id="ix-77">field</a> equations.

Field equations can be written in the Hamiltonian form

```math
\dot{\phi}^{\alpha} = \frac{\partial H}{\partial \pi_{\alpha}} , \quad \dot{\pi}_{\alpha} = - \frac{\partial H}{\partial \phi^{\alpha}}
```

## <a id="s-examples"></a>Examples:

1. <a id="ix-168">Klein-Gordon</a> Field, real

<a id="eq-166"></a>

```math
\mathscr{L}_{K} = - \tfrac{1}{2} c^{2} \left\{ \sum_{\mu} \left( \frac{\partial \psi}{\partial x_{\mu}} \right)^{2} + \mu^{2} \psi^{2} \right\} \qquad \text{(166)}
```

2. Klein-Gordon Field, complex

<a id="eq-167"></a>

```math
\mathscr{L}_{K}^{\prime} = - c^{2} \left\{ \sum_{\mu} \left( \frac{\partial \psi}{\partial x_{\mu}} \frac{\partial \psi^{*}}{\partial x_{\mu}} \right) + \mu^{2} \psi \psi^{*} \right\} \qquad \text{(167)}
```

where we consider $`\psi`$ and $`\psi^{*}`$ independent one-component fields.

3. <a id="ix-169">Maxwell</a> Field, four component $`A_{\mu}`$, <a id="ix-122">Fermi</a> form,

<a id="eq-168"></a>

```math
\mathscr{L}_{M} = - \tfrac{1}{4} \sum_{\mu ,\nu} \left( \frac{\partial A_{\nu}}{\partial x_{\mu}} - \frac{\partial A_{\mu}}{\partial x_{\nu}} \right)^{2} - \tfrac{1}{2} \sum_{\mu} \left( \frac{\partial A_{\mu}}{\partial x_{\mu}} \right)^{2} \qquad \text{(168)}
```

4. <a id="ix-167">Dirac</a> Field

<a id="eq-169"></a>

```math
\mathscr{L}_{D} = - \hbar c \overline{\psi} \left( \sum_{\lambda} \gamma_{\lambda} \frac{\partial}{\partial x_{\lambda}} + \mu \right) \psi \quad \mu = \frac{mc}{\hbar} \qquad \text{(169)}
```

5. Dirac Field interacting with Maxwell Field

<a id="eq-170"></a>

```math
\mathscr{L}_{Q} = \mathscr{L}_{D} + \mathscr{L}_{M} - \sum_{\lambda} ieA_{\lambda} \overline{\psi} \gamma_{\lambda} \psi \qquad \text{(170)}
```

here $`Q`$ stands for <a id="ix-252">quantum electrodynamics</a>.

<a id="problem-5"></a>_Problem 5._ Work out these examples: find the field equations, the momentum conjugate to each component of the field, and the Hamiltonian function, (the momenta and Hamiltonian defined for the case of a flat space $`\sigma`$ only). Verify that the Hamiltonian gives a correct canonical representation of the field equations as Hamiltonian equations of motion.

## <a id="s-quantum-relativistic-field-theory"></a>Quantum Relativistic Field Theory

The classical relativistic field theories were usually quantized by using the Hamiltonian form of the field equations and bringing in the commutation relations between coordinates and momenta taken from non-relativistic quantum mechanics. For this approach see <a id="ix-282">Wentzel</a>’s book. It is a very bad method, it is complicated; and it is not at all obvious or even easy to prove that the theory so made is relativistic, because the whole Hamiltonian approach is non-covariant.

Just recently we learnt a much better way of doing it, which I shall now expound in these lectures. It is due to <a id="ix-137">Feynman</a> and <a id="ix-274">Schwinger</a>.<sup><a id="fnref-16" href="#fn-16">16</a></sup>

<div align="right"><a href="book.pdf#page=40" target="_blank" title="This page in the PDF"><sup>[p. 34]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p35" href="book.pdf#page=41" target="_blank" title="This page in the PDF"><sup>[p. 35]</sup></a> <sup>FIELD THEORY</sup>

<a id="references"></a>References: R. P. Feynman, _Rev. Mod. Phys._ **20** (1948) 367

_Phys. Rev._ **80** (1950) 440

J. Schwinger, _Phys. Rev._ **82** (1951) 914

It is relativistic all the way, and it is much simpler than the old methods. It is based directly on the Action Principle form of the classical theory which I have just given you, not the Hamiltonian form.

In the quantum theory the $`\phi^{\alpha}`$ are operators defined at each point of space-time as before. They satisfy the same field equations as before, and this is ensured if we assume that the Action Principle

<a id="eq-171"></a>

```math
\begin{aligned} \delta I ( \Omega ) &= 0 \\ I ( \Omega ) &= \frac{1}{c} \int_{\Omega} \mathscr{L} \left( \phi^{\alpha} ,\phi_{\mu}^{\alpha} \right) d^{4} x \end{aligned} \qquad \text{(171)}
```

holds for all variations $`\delta \phi^{\alpha}`$ of the operators vanishing on the boundaries of $`\Omega`$.

In the quantum theory, because of complementarity relations, it is not possible to give numerical values to all field operators throughout a physical motion. In fact the state of motion is specified by giving numerical values to the $`\phi^{\alpha}`$ on _one_ space-like surface. The future of the state of motion cannot then be determined from the field equations, which are in general second-order differential equations. Therefore the action principle (171) which was enough for the classical theory is no longer enough. We must make some _additional_ statement about the behaviour of $`\delta I`$ for variations $`\delta \phi^{\alpha}`$ which are not zero on the boundaries of $`\Omega`$.

A state of motion is specified by specifying a space-time surface $`\sigma`$ and a set of numerical values $`\phi^{\prime \alpha}`$ for the eigenvalue which the operators $`\phi^{\alpha}`$ on $`\sigma`$ have in this state. The state is denoted by the Dirac <a id="ix-83">ket</a> vector $`| \phi^{\prime \alpha} ,\sigma \rangle`$. This is a special kind of state in which the $`\phi^{\alpha}`$ on $`\sigma`$ have eigenvalues: the general state is a linear combination of $`| \phi^{\prime \alpha} ,\sigma \rangle`$ with various values of $`\phi^{\prime \alpha}`$. The physically observable quantities are expressions such as the matrix element

<a id="eq-172"></a>

```math
\left\langle \phi_{1}^{\prime \alpha} ,\sigma_{1} \phi^{\beta} ( x ) \phi_{2}^{\prime \alpha} ,\sigma_{2} \right\rangle \qquad \text{(172)}
```

of the field operator $`\phi^{\beta} ( x )`$ between the two states specified by $`\phi_{1}^{\prime \alpha}`$ on $`\sigma_{1}`$ and by $`\phi_{2}^{\prime \alpha}`$ on $`\sigma_{2}`$. In particular, the <a id="ix-9">transition</a> <a id="ix-233">probability</a> <a id="ix-6">amplitude</a> between the two states is

<a id="eq-173"></a>

```math
\langle \phi_{1}^{\prime \alpha} ,\sigma_{1} | \phi_{2}^{\prime \alpha} ,\sigma_{2} \rangle \qquad \text{(173)}
```

The squared modulus of this gives the probability of finding the values $`\phi_{1}^{\prime \alpha}`$ for the fields on $`\sigma_{1}`$, in the motion which is defined by the fields being given the definite values $`\phi_{2}^{\prime \alpha}`$ on $`\sigma_{2}`$.

## <a id="s-the-feynman-method-of-quantization"></a>The Feynman Method of <a id="ix-129">Quantization</a>

The Feynman method of quantizing the theory consists in writing down an explicit formula for the transition amplitude (173). Namely

<a id="eq-174"></a>

```math
\langle \phi_{1}^{\prime \alpha} ,\sigma_{1} | \phi_{2}^{\prime \alpha} ,\sigma_{2} \rangle = N \sum_{H} \exp \left\{ \frac{i}{\hbar} I_{H} ( \Omega ) \right\} \qquad \text{(174)}
```

Here $`H`$ represents a History of the fields between $`\sigma_{2}`$ and $`\sigma_{1}`$, i.e. any set of classical functions $`\phi^{\alpha} ( x )`$ which are defined in the region $`\Omega`$ between $`\sigma_{2}`$ and $`\sigma_{1}`$ and which take the values $`\phi_{1}^{\prime \alpha}`$ on $`\sigma_{1}`$ and $`\phi_{2}^{\prime \alpha}`$ on $`\sigma_{2} . I_{H} ( \Omega )`$ is the value of $`I ( \Omega )`$ calculated with these particular functions. The sum $`\sum H`$ is taken over all possible histories, a continuously infinite sum whose exact mathematical definition is not easy to formulate. $`N`$ is a normalization factor independent of the particular states considered, chosen so as to make the sum of the squares of the amplitudes from a given state to all other states equal to 1. This formula is derived by Feynman from very general considerations, applying a Huyghens principle to the solution of wave-mechanics just as it is done in wave-optics. By this one formula the whole theory is quantized and the answer to any<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="book.pdf#page=41" target="_blank" title="This page in the PDF"><sup>[p. 35]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p36" href="book.pdf#page=42" target="_blank" title="This page in the PDF"><sup>[p. 36]</sup></a> <sup>FIELD THEORY</sup></span> physical problem in principle given. The method applies not only to field theory but to ordinary NR quantum theory too. We do not try to derive or justify the Feynman formula here. We just show that it gives the same results as the usual QM. For a discussion of the difficulties in defining the sum $`\sum H`$, and a method of doing it in simple cases, see C. <a id="ix-215">Morette</a>, _Phys. Rev._ **81** (1951) 848.

From formula (174) we derive at once the most general _Correspondence Principle_ giving us back the classical theory in the limit as $`\hbar \to 0`$. For suppose $`\hbar \to 0`$ then the exponential factor in (174) becomes an extremely rapidly oscillating function of $`H`$ for all histories $`H`$ _except_ that one for which $`I ( \Omega )`$ is stationary. Therefore in the limit the sum $`\sum H`$ reduces to the contribution from the classical motion leading from $`\phi_{2}^{\prime \alpha}`$ on $`\sigma_{2}`$ to $`\phi_{1}^{\prime \alpha}`$ on $`\sigma_{1}`$, all other contributions interfering destructively. The classical motion is defined by the condition that<sup><a id="fnref-17" href="#fn-17">17</a></sup> its $`\delta I ( \Omega ) = 0`$ for all small variations of the $`\phi^{\alpha}`$ between $`\sigma_{2}`$ and $`\sigma_{1}`$. This passage to the classical theory is precisely analogous to the passage from wave-optics to geometrical optics when the wave-length of light is allowed to tend to zero. The <a id="ix-283">WKB approximation</a> is gotten by taking $`\hbar`$ small but not quite zero.

To establish a connection between the Feynman method and the ordinary method of <a id="ix-130">quantization</a>, Feynman has to define what he means by an operator in his formulation. This he does as follows: Let $`x`$ be any space-time point inside $`\Omega`$. Let $`\mathcal{O} ( x )`$ be any field operator defined at $`x`$, for example $`\phi^{\beta} ( x )`$ or $`\phi_{\mu}^{\beta} ( x )`$. Then $`\mathcal{O} ( x )`$ is given a meaning by defining its matrix element between the states $`| \phi_{2}^{\prime \alpha} ,\sigma_{2} \rangle`$ and $`| \phi_{1}^{\prime \alpha} ,\sigma_{1} \rangle`$, where $`\sigma_{2}`$ and $`\sigma_{1}`$ are any two surfaces to the past and future of $`x`$. This matrix element is

<a id="eq-175"></a>

```math
\langle \phi_{1}^{\prime \alpha} ,\sigma_{1} | \mathcal{O} ( x ) | \phi_{2}^{\prime \alpha} ,\sigma_{2} \rangle = N \sum_{H} \mathcal{O}_{H} ( x ) \exp \left\{ \frac{i}{\hbar} I_{H} ( \Omega ) \right\} \qquad \text{(175)}
```

The number $`\mathcal{O}_{H}`$ is just the value which the expression $`\mathcal{O}`$ takes when the $`\phi^{\alpha}`$ are given the values which they have in the history $`H`$. It is easily verified that the definitions (174) and (175) are physically reasonable and give the right formal properties of transition <a id="ix-7">amplitudes</a> and operator matrix elements.

The Feynman method has one fatal drawback: we cannot use it until we have some way of calculating or at least using the sums over histories, and so far nobody has suggested a practical way of doing this. But Schwinger has shown how to derive from the Feynman method an <a id="ix-2">Action</a> Principle formulation of the theory which avoids this difficulty.

## <a id="s-the-schwinger-action-principle"></a>The Schwinger Action Principle

Let the sets of eigenvalues $`\phi_{1}^{\prime \alpha}`$ and $`\phi_{2}^{\prime \alpha}`$ in (174) be held fixed. Let the numbers $`\phi_{H}^{\alpha} ( x )`$ be varied so that $`\phi_{H}^{\alpha} ( x )`$ is replaced by $`\phi_{H}^{\alpha} ( x ) + \delta \phi^{\alpha} ( x )`$ where $`\delta \phi^{\alpha} ( x )`$ is an arbitrary infinitesimal c-number quantity. Let the surfaces $`\sigma_{1}`$ and $`\sigma_{2}`$ be varied so that the point $`x_{\mu}`$ moves to $`x_{\mu} + \delta x_{\mu}`$. And let the function $`\mathscr{L}`$ also be varied so that it is replaced by $`\mathscr{L} + \delta \mathscr{L}`$ where $`\delta \mathscr{L}`$ is any expression involving the $`\phi^{\alpha}`$ and $`\phi_{\mu}^{\alpha}`$. Under this triple variation (174) gives

<a id="eq-176"></a>

```math
\delta \langle \phi_{1}^{\prime \alpha} ,\sigma_{1} | \phi_{2}^{\prime \alpha} ,\sigma_{2} \rangle = N \sum_{H} \left\{ \frac{i}{\hbar} \delta I_{H} ( \Omega ) \exp \left( \frac{i}{\hbar} I_{H} ( \Omega ) \right) \right\} \qquad \text{(176)}
```

Using (175) this may be written

<a id="eq-177"></a>

```math
\delta \langle \phi_{1}^{\prime \alpha} ,\sigma_{1} | \phi_{2}^{\prime \alpha} ,\sigma_{2} \rangle = \frac{i}{\hbar} \langle \phi_{1}^{\prime \alpha} ,\sigma_{1} | \delta I ( \Omega ) | \phi_{2}^{\prime \alpha} ,\sigma_{2} \rangle . \qquad \text{(177)}
```

Here $`\delta I ( \Omega )`$ is the operator obtained by making the three variations on the operator $`I ( \Omega )`$. Formally $`\delta I ( \Omega )`$ is the same as the variation obtained in the classical theory,

<a id="eq-178"></a>

```math
\begin{aligned} \delta I ( \Omega ) &= \frac{1}{c} \int_{\Omega} \left\{ \delta \mathscr{L} + \sum_{\alpha ,\mu} \left( \frac{\partial \mathscr{L}}{\partial \phi^{\alpha}} - \frac{\partial}{\partial x_{\mu}} \frac{\partial \mathscr{L}}{\partial \phi_{\mu}^{\alpha}} \right) \delta \phi^{\alpha} \right\} d^{4} x \\ & \quad + \left\{ \int_{\sigma_{1}} - \int_{\sigma_{2}} \right\} \sum_{\alpha ,\mu} \left\{ \pi_{\alpha} \delta \phi^{\alpha} + \left( \frac{1}{c} n_{\mu} \mathscr{L} - \phi_{\mu}^{\alpha} \pi_{\alpha} \right) \delta x_{\mu} \right\} d\sigma \end{aligned} \qquad \text{(178)}
```

<div align="right"><a href="book.pdf#page=42" target="_blank" title="This page in the PDF"><sup>[p. 36]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p37" href="book.pdf#page=43" target="_blank" title="This page in the PDF"><sup>[p. 37]</sup></a> <sup>FIELD THEORY</sup>

Only now everything on the RHS of (178) is an operator.

Now what is the meaning of this triple variation as applied to the left side of (174)? Since the $`\phi_{H}^{\alpha} ( x )`$ are only variables of summation, the change from $`\phi_{H}^{\alpha} ( x )`$ to $`\phi_{H}^{\alpha} ( x ) + \delta \phi^{\alpha} ( x )`$ only affects the left side in changing the boundary values which $`\phi_{H}^{\alpha} ( x )`$ must take on $`\sigma_{1}`$ and $`\sigma_{2}`$. Thus instead of $`\phi_{H}^{\alpha} ( x ) = \phi_{1}^{\alpha \prime \prime} ( x )`$ on $`\sigma_{1}`$ we now have the new summation variable

```math
\phi_{H}^{\alpha} ( x ) + \delta \phi^{\alpha} = \phi_{1}^{\alpha \prime \prime} ( x ) + \delta \phi^{\alpha} \quad \text{ on } \sigma_{1}
```

Therefore the change in $`\phi_{H}^{\alpha}`$ is equivalent simply to changing

```math
\phi_{1}^{\alpha \prime \prime} \quad \text{ to } \quad \phi_{1}^{\alpha \prime \prime} + \delta \phi^{\alpha} \quad \text{ on } \sigma_{1}
```

```math
\phi_{2}^{\alpha \prime} \quad \text{ to } \quad \phi_{2}^{\alpha \prime} + \delta \phi^{\alpha} \quad \text{ on } \sigma_{2} .
```

The change in $`\mathscr{L}`$ and in the position of $`\sigma`$ produces a change in the left side of (174), by virtue of the change in the operators $`\phi^{\alpha}`$ on $`\sigma_{1}`$ and $`\sigma_{2}`$ resulting from the variations $`\delta \mathscr{L}`$ and $`\delta x_{\mu}`$ in consequence of the field equations.

Hence the net result of the triple variation on the left side of (174) is to give the change in the matrix element $`\langle \phi_{1}^{\alpha \prime \prime} ,\sigma_{1} | \phi_{2}^{\alpha \prime} ,\sigma_{2} \rangle`$ if the $`\phi_{1}^{\alpha \prime \prime}`$ and $`\phi_{2}^{\alpha \prime}`$ are left fixed, the operators $`\phi^{\alpha} ( x )`$ on $`\sigma_{1}`$ and $`\sigma_{2}`$ being modified in consequence of the variations $`\delta \mathscr{L}`$ and $`\delta x_{\mu}`$ according to the field equations, and in addition $`\phi^{\alpha} ( x )`$ on $`\sigma_{1}`$ and $`\sigma_{2}`$ being changed to $`\phi^{\alpha} ( x ) - \delta \phi^{\alpha} ( x )`$.

Schwinger takes equation (177) as the fundamental principle for setting up the quantum theory. Thus he gets rid of the unpleasant $`\sum H`$. Out of this <a id="ix-3">action</a> principle come very simply all the main features of a quantum field theory, A – G below.

### <a id="s-a-the-field-equations"></a>A. The Field Equations

If we take the special case of a variation $`\delta \phi^{\alpha}`$ which vanishes on the boundary of $`\Omega`$ and $`\delta \mathscr{L} = \delta x_{\mu} = 0`$, then $`\langle \phi_{1}^{\alpha \prime} ,\sigma_{1} | \phi_{2}^{\alpha \prime} ,\sigma_{2} \rangle`$ depends only on the operators $`\phi^{\alpha}`$ on $`\sigma_{1}`$ and $`\sigma_{2}`$ and is unaffected by the variation. Therefore for all such variations

<a id="eq-171"></a>

```math
\delta I ( \Omega ) = 0 \qquad \text{(171)}
```

<a id="eq-179"></a>

```math
\frac{\partial \mathscr{L}}{\partial \phi^{\alpha}} - \sum_{\mu} \frac{\partial}{\partial x_{\mu}} \frac{\partial \mathscr{L}}{\partial \phi_{\mu}^{\alpha}} = 0 \qquad \text{(179)}
```

That is to say, the classical action principle and the classical field equations are valid for the quantum field operators.

We see that (177) is exactly the kind of generalization we want of the old variation principle (171). It includes the information, necessary for a quantum theory, concerning the effect on $`I ( \Omega )`$ of variations not vanishing at the boundary of $`\Omega`$.

### <a id="s-b-the-schrodinger-equation-for-the-state-function"></a>B. The Schrödinger Equation for the State-function

Specialize $`\sigma_{1}`$ and $`\sigma_{2}`$ to be the whole space at the times $`t_{1}`$ and $`t_{2}`$. Then

```math
\langle \phi_{1}^{\prime \alpha} ,\sigma_{1} | \phi_{2}^{\prime \alpha} ,\sigma_{2} \rangle = \langle \phi_{1}^{\prime \alpha} ,t_{1} | \phi_{2}^{\prime \alpha} ,t_{2} \rangle = \Psi ( \phi_{1}^{\prime \alpha} ,t_{1} )
```

is a Schrödinger wave-function giving the probability amplitude for finding the system in the state $`\phi_{1}^{\prime \alpha}`$ at the time $`t_{1}`$, given the initial conditions $`\phi_{2}^{\prime \alpha}`$ at $`t_{2}`$. The development of $`\Psi`$ $`( \phi_{1}^{\prime \alpha} ,t_{1} )`$ with time $`t_{1}`$ is thus a description of the development of the state of the system with time in the Schrödinger representation.

Take in (177) a variation in which $`\delta \phi^{\alpha} = \delta \mathscr{L} = 0`$, the surface $`\sigma_{1}`$ being just moved through the displacement $`\delta t`$ in the time direction. Then using (165) and (164)

```math
\delta \Psi ( \phi_{1}^{\prime \alpha} ,t_{1} ) = - \frac{i}{\hbar} \langle \phi_{1}^{\prime \alpha} ,t_{1} | H ( t_{1} ) | \phi_{2}^{\prime \alpha} ,t_{2} \rangle \delta t_{1}
```

<div align="right"><a href="book.pdf#page=43" target="_blank" title="This page in the PDF"><sup>[p. 37]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p38" href="book.pdf#page=44" target="_blank" title="This page in the PDF"><sup>[p. 38]</sup></a> <sup>FIELD THEORY</sup>

or

<a id="eq-180"></a>

```math
i \hbar \frac{d}{dt} \langle \phi_{1}^{\prime \alpha} ,t_{1} | \phi_{2}^{\prime \alpha} ,t_{2} \rangle = \langle \phi_{1}^{\prime \alpha} ,t_{1} | H ( t_{1} ) | \phi_{2}^{\prime \alpha} ,t_{2} \rangle \qquad \text{(180)}
```

This is the ordinary Schrödinger <a id="ix-263">equation</a> in Dirac’s <a id="ix-89">notation</a>. It shows that the Schwinger <a id="ix-269">action principle</a> contains enough information for predicting the future behaviour of a system given initially in a known quantum state.

### <a id="s-c-operator-form-of-the-schwinger-principle"></a>C. Operator Form of the Schwinger Principle

<a id="ix-126">Feynman</a> defined operators by giving the formula (175) for their matrix elements between states specified on two different surfaces. The initial state had to be specified in the past, the final state in the future, the operator referring to some particular time which is taken as present.

The usual and generally more useful way of defining operators is to specify their matrix elements between states defined on the same surface. Thus we are interested in a matrix element

<a id="eq-181"></a>

```math
\langle \phi^{\prime \alpha} ,\sigma | \mathcal{O} | \phi^{\prime \prime \alpha} ,\sigma \rangle \qquad \text{(181)}
```

where $`\phi^{\prime \alpha}`$ and $`\phi^{\prime \prime \alpha}`$ are given sets of eigenvalues and $`\sigma`$ is a surface which may be past, present or future in relation to the field-points to which $`\mathcal{O}`$ refers.

Suppose that a reference surface $`\sigma_{o}`$ is chosen in the remote past. Let the $`\phi^{\alpha} ,\sigma`$ and $`\mathscr{L}`$ be varied in such a way that everything on $`\sigma_{o}`$ remains fixed. For such a variation, (178) gives if we assume that (179) holds

<a id="eq-182"></a>

```math
\delta I ( \Omega ) = \frac{1}{c} \int_{\Omega} \delta \mathscr{L} d^{4} x + \int_{\sigma} \sum_{\alpha ,\mu} \left\{ \pi_{\alpha} \delta \phi^{\alpha} + \left( \frac{1}{c} n_{\mu} \mathscr{L} - \phi_{\mu}^{\alpha} \pi_{\alpha} \right) \delta x_{\mu} \right\} d\sigma \qquad \text{(182)}
```

where $`\Omega`$ is the region bounded by $`\sigma_{o}`$ and $`\sigma`$. Let us now first calculate the variation of (181) arising from the change in the meaning of the states $`| \phi^{\prime \alpha} ,\sigma \rangle`$ and $`| \phi^{\prime \prime \alpha} ,\sigma \rangle`$. The operator $`\mathcal{O}`$ itself is at this point fixed and not affected by the variations in $`\phi^{\alpha} , \sigma`$ and $`\mathscr{L}`$. Then

<a id="eq-183"></a>

```math
\langle \phi^{\prime \alpha} ,\sigma | \mathcal{O} | \phi^{\prime \prime \alpha} ,\sigma \rangle = \sum_{\phi_{o}^{\prime}} \sum_{\phi \prime \prime_{o}} \langle \phi^{\prime \alpha} ,\sigma \phi_{o}^{\prime \alpha} ,\sigma_{o} \rangle \langle \phi_{o}^{\prime \alpha} ,\sigma_{o} \mathcal{O} | \phi_{o}^{\prime \prime \alpha} ,\sigma_{o} \rangle \langle \phi_{o}^{\prime \prime \alpha} ,\sigma_{o} \phi^{\prime \prime \alpha} ,\sigma \rangle \qquad \text{(183)}
```

therefore, denoting

```math
\langle \phi^{\prime \alpha} ,\sigma | \mathcal{O} | \phi^{\prime \prime \alpha} ,\sigma \rangle = \langle \sigma^{\prime} | \mathcal{O} | \sigma^{\prime \prime} \rangle \quad \text{ etc } . , \text{ we have }
```

```math
\delta \langle \sigma^{\prime} | \mathcal{O} | \sigma^{\prime \prime} \rangle = \sum_{\prime} \sum_{\prime \prime} ( \delta \langle \sigma^{\prime} | \sigma_{o}^{\prime} \rangle ) \langle \sigma_{o}^{\prime} | \mathcal{O} | \sigma_{o}^{\prime \prime} \rangle \langle \sigma_{o}^{\prime \prime} | \sigma^{\prime \prime} \rangle + \sum_{\prime} \sum_{\prime \prime} \langle \sigma^{\prime} | \sigma_{o}^{\prime} \rangle \langle \sigma_{o}^{\prime} | \mathcal{O} | \sigma_{o}^{\prime \prime} \rangle ( \delta \langle \sigma_{o}^{\prime \prime} | \sigma^{\prime \prime} \rangle )
```

because $`| \phi_{o}^{\prime \alpha} \rangle`$ and $`| \phi_{o}^{\prime \prime \alpha} \rangle`$ are not changed by the variation, and neither is $`\mathcal{O}`$. Therefore, using (177) we have

```math
\delta \langle \sigma^{\prime} | \mathcal{O} | \sigma^{\prime \prime} \rangle = \sum_{\prime} \sum_{\prime \prime} \frac{i}{\hbar} \langle \sigma^{\prime} | \delta I_{\sigma - \sigma_{o}} \mathcal{O} | \sigma^{\prime \prime} \rangle + \sum_{\prime} \sum_{\prime \prime} \frac{i}{\hbar} \langle \sigma^{\prime} | \mathcal{O} \delta I_{\sigma_{o} - \sigma} | \sigma^{\prime \prime} \rangle
```

where the subscript $`\sigma - \sigma_{o}`$ refers to the surface integrals in (178). Since $`\delta I_{\sigma - \sigma_{o}} = - \delta I_{\sigma_{o} - \sigma}`$, we get finally

<a id="eq-184"></a>

```math
\delta \langle \phi^{\prime \alpha} ,\sigma | \mathcal{O} | \phi^{\prime \prime \alpha} ,\sigma \rangle = \frac{i}{\hbar} \langle \phi^{\prime \alpha} ,\sigma | \boldsymbol{[} \delta I ( \Omega ) , \mathcal{O} \boldsymbol{]} | \phi^{\prime \prime \alpha} ,\sigma \rangle \qquad \text{(184)}
```

where $`\boldsymbol{[} P,R \boldsymbol{]} = PR - RP`$. This applies for the case when $`\mathcal{O}`$ is fixed and the states vary.

Now we want to calculate the variation of $`\langle \phi^{\prime \alpha} ,\sigma | \mathcal{O} | \phi^{\prime \prime \alpha} ,\sigma \rangle`$ for the case when the states are fixed, and $`\mathcal{O} = \mathcal{O} ( \phi^{\alpha} ( \sigma ) )`$ changes. This, however, will be the same as for the previous case, except with the opposite sign, because the variation of the matrix element<sup><a id="fnref-18" href="#fn-18">18</a></sup>

<a id="eq-185"></a>

```math
\langle \phi^{\prime \alpha} ,\sigma | \mathcal{O} | \phi^{\prime \prime \alpha} ,\sigma \rangle \qquad \text{(185)}
```

if _both_ the states and $`\mathcal{O}`$ change simultaneously is zero. Therefore, if we use a representation in which matrix elements of $`\mathcal{O}`$ are defined between states _not_ subject to variation we get<sup><a id="fnref-19" href="#fn-19">19</a></sup>

<a id="eq-186"></a>

```math
i \hbar \delta \mathcal{O} ( \sigma ) = \boldsymbol{[} \delta I ( \Omega ) , \mathcal{O} ( \sigma ) \boldsymbol{]} \qquad \text{(186)}
```

This is the Schwinger action principle in operator form. It is related to (177) exactly as the Heisenberg representation is to the Schrödinger representation in elementary quantum mechanics.

<div align="right"><a href="book.pdf#page=44" target="_blank" title="This page in the PDF"><sup>[p. 38]</sup></a></div>
<hr class="page" style="height:2px;border:0;background:currentColor;opacity:0.25">
<a id="p39" href="book.pdf#page=45" target="_blank" title="This page in the PDF"><sup>[p. 39]</sup></a> <sup>FIELD THEORY</sup>

### <a id="s-d-canonical-commutation-laws"></a>D. The Canonical Commutation Laws

Taking for $`\sigma`$ the space at time $`t`$, for $`\mathcal{O} ( \sigma )`$ the operator $`\phi^{\alpha} ( r,t )`$ at the space-point $`r`$, and $`\delta x_{\mu} = \delta \mathscr{L} = 0`$ we have by (182) and (186) for an arbitrary variation $`\delta \phi^{\alpha}`$

<a id="eq-187"></a>

```math
- i \hbar \delta \phi^{\alpha} ( r,t ) = \sum_{\beta} \int \boldsymbol{[} \pi_{\beta} ( r^{\prime} ,t ) \delta \phi^{\beta} ( r^{\prime} ,t ) ,\phi^{\alpha} ( r,t ) \boldsymbol{]} d^{3} \boldsymbol{r}^{\prime} \qquad \text{(187)}
```

because $`d\sigma = - n_{\mu} d\sigma_{\mu} = - i ( - idx_{1}^{\prime} dx_{2}^{\prime} dx_{3}^{\prime} ) = - d^{3} r^{\prime}`$ by (158); the unit vector in the _increasing_ time direction is $`i`$, and this is the outward direction since we choose $`\sigma_{o}`$ in the past. Hence for every $`r,r^{\prime}`$

<a id="eq-188"></a>

```math
\boldsymbol{[} \phi^{\alpha} ( r,t ) ,\pi_{\beta} ( r^{\prime} ,t ) \boldsymbol{]} = i \hbar \delta_{\alpha \beta} \delta^{3} ( \boldsymbol{r} - \boldsymbol{r}^{\prime} ) \qquad \text{(188)}
```

Also since the $`\phi^{\alpha} ( r )`$ on $`\sigma`$ are assumed independent variables,

<a id="eq-189"></a>

```math
\boldsymbol{[} \phi^{\alpha} ( r,t ) ,\phi^{\beta} ( r^{\prime} ,t ) \boldsymbol{]} = 0 \qquad \text{(189)}
```

So this method gives automatically the correct canonical commutation laws for the fields. There is no need to prove that the commutation rules are consistent with the field equations, as was necessary in the older methods.

### <a id="s-e-the-heisenberg-equation-of-motion-for-the-operators"></a>E. The Heisenberg Equation of Motion for the Operators

Suppose that $`\sigma`$ is a flat surface at time $`t`$, and that a variation is made by moving the surface through the small time $`\delta t`$ as in B above. But now let $`\mathcal{O} ( t ) = \mathcal{O} ( \sigma )`$ be an operator built up out of the field-operators $`\phi^{\alpha}`$ on $`\sigma`$. Then by (165) and (186) the change in $`\mathcal{O} ( t )`$ produced by the variation is given by

```math
i \hbar \delta \mathcal{O} ( t ) = \boldsymbol{[} - H ( t ) \delta t, \mathcal{O} ( t ) \boldsymbol{]}
```

That is to say, $`\mathcal{O} ( t )`$ satisfies the Heisenberg equation of motion

<a id="eq-190"></a>

```math
i \hbar \frac{d \mathcal{O} ( t )}{dt} = \boldsymbol{[} \mathcal{O} ( t ) ,H ( t ) \boldsymbol{]} \qquad \text{(190)}
```

where $`H ( t )`$ is the total Hamiltonian operator.

### <a id="s-f-general-covariant-commutation-laws"></a>F. General Covariant Commutation Laws

From (186) we derive at once the general covariant form of the commutation laws discovered by Peierls in 1950 <a id="refback-13-1"></a>[[13]](#ref-13). This covariant form is not easy to reach in the Hamiltonian formalism.

Let two field points $`z`$ and $`y`$ be given, and two operators $`\mathcal{R} ( z )`$ and $`\mathcal{Q} ( y )`$ depending on the field quantities $`\phi^{\alpha}`$ at $`z`$ and $`y`$. Let a reference surface $`\sigma_{o}`$ be fixed, past of both $`z`$ and $`y`$. Suppose the quantity,

<a id="eq-191"></a>

```math
\delta_{\mathcal{R}} ( \mathscr{L} ) = \epsilon \delta^{4} ( x - z ) \mathcal{R} ( z ) \qquad \text{(191)}
```

is added to the Lagrangian density $`\mathscr{L} ( x )`$, where $`\epsilon`$ is an infinitesimal c-number This will make at most a certain infinitesimal change $`\epsilon \delta_{\mathcal{R}} \phi^{\alpha} ( x )`$ in the solutions $`\phi^{\alpha} ( x )`$ of the field equations. Supposing the new $`\phi^{\alpha} ( x )`$ to be identical with the old one on $`\sigma_{o}`$ then $`\delta_{\mathcal{R}} \phi^{\alpha} ( x )`$ is different from zero only in the future light-cone of $`z`$.

Similarly adding

<a id="eq-192"></a>

```math
\delta_{\mathcal{Q}} ( \mathscr{L} ) = \epsilon \delta^{4} ( x - y ) \mathcal{Q} ( y ) \qquad \text{(192)}
```

to $`\mathscr{L} ( x )`$ produces at most a change $`\epsilon \delta_{\mathcal{Q}} \phi^{\alpha} ( x )`$ in the $`\phi^{\alpha} ( x )`$. Let $`\epsilon \delta_{\mathcal{R}} \mathcal{Q} ( y )`$ be the change in $`\mathcal{Q} ( y )`$ produced by the addition (191), while $`\epsilon \delta_{\mathcal{Q}} \mathcal{R} ( z )`$ be the change in $`\mathcal{R} ( z )`$ produced by (192). Suppose $`y`$ lies on a surface<span class="page" style="float:left;width:100%;margin:0.4em 0 0.6em"><span style="display:block;text-align:right"><a href="book.pdf#page=45" target="_blank" title="This page in the PDF"><sup>[p. 39]</sup></a></span><span style="display:block;height:2px;background:currentColor;opacity:0.25"></span><a id="p40" href="book.pdf#page=46" target="_blank" title="This page in the PDF"><sup>[p. 40]</sup></a> <sup>FIELD THEORY</sup></span> $`\sigma`$ lying in the future of $`z`$. Then we take $`\mathcal{Q} ( y )`$ for $`\mathcal{O} ( \sigma )`$ in (186), and $`\delta \mathscr{L}`$ given by (191). The $`\delta I ( \Omega )`$ given by (182) reduces then simply to

```math
\delta I ( \Omega ) = \frac{1}{c} \epsilon \mathcal{R} ( z )
```

It is assumed that there is no intrinsic change $`\delta \phi^{\alpha}`$ of $`\phi^{\alpha}`$ or $`\delta x_{\mu}`$ of $`\sigma`$ apart from the change whose effect is already included in the $`\delta \mathscr{L}`$ term. Thus (186) gives

<a id="eq-193"></a>

```math
\begin{aligned} \boldsymbol{[} \mathcal{R} ( z ) , \mathcal{Q} ( y ) \boldsymbol{]} &= i \hbar c\delta_{\mathcal{R}} \mathcal{Q} ( y ) ( y_{0} >z_{0} ) \\ \boldsymbol{[} \mathcal{R} ( z ) , \mathcal{Q} ( y ) \boldsymbol{]} &= - i \hbar c\delta_{\mathcal{Q}} \mathcal{R} ( z ) ( z_{0} >y_{0} ) \end{aligned} \qquad \text{(193)}
```

When $`y`$ and $`z`$ are separated by a space-like interval, the commutator is zero, because the disturbance $`\mathcal{R} ( z )`$ propagates with a velocity at most $`c`$ and therefore can affect things only in the future lightcone of $`z`$; this means $`\delta_{\mathcal{R}} \mathcal{Q} ( y ) = 0`$ in this case.

<a id="ix-222">Peierls</a>’ <a id="ix-220">formula</a>, valid for any pair of field operators, is

<a id="eq-194"></a>

```math
\boldsymbol{[} \mathcal{R} ( z ) , \mathcal{Q} ( y ) \boldsymbol{]} = i \hbar c \{ \delta_{\mathcal{R}} \mathcal{Q} ( y ) - \delta_{\mathcal{Q}} \mathcal{R} ( z ) \} \qquad \text{(194)}
```

This is a useful formula for calculating commutators in a covariant way.

### <a id="s-g-anticommuting-fields"></a>G. Anticommuting Fields

There is one type of field theory which can be constructed easily by Schwinger’s <a id="ix-270">action principle</a>, but which does not come out of <a id="ix-131">Feynman</a>’s picture. Suppose a classical field theory in which a group of field operators $`\psi^{\alpha}`$ always occurs in the <a id="ix-84">Lagrangian</a> in bilinear combinations like $`\overline{\psi}^{\beta} \psi^{\alpha}`$ with the group of field operators $`\overline{\psi}`$. Examples, the Dirac $`\mathscr{L}_{D}`$ and the quantum electrodynamics $`\mathscr{L}_{Q}`$.

Then instead of taking every $`\phi^{\alpha}`$ on a given surface $`\sigma`$ to commute as in (189), we may take every pair of $`\psi^{\alpha}`$ to <a id="ix-24">anticommute</a>, thus<sup><a id="fnref-20" href="#fn-20">20</a></sup>

<a id="eq-195"></a>

```math
\{ \psi^{\alpha} ( r,t ) ,\psi^{\beta} ( r^{\prime} ,t ) \} = 0 \quad \{ \mathcal{P} , \mathcal{R} \} = \mathcal{P} \mathcal{R} + \mathcal{R} \mathcal{P} \qquad \text{(195)}
```

The bilinear combination will still commute, like the $`\phi^{\alpha}`$’s did before. The $`\psi^{\alpha}`$ commute as before with any field quantities on $`\sigma`$ other than the $`\psi`$ and $`\overline{\psi}`$. Schwinger then assumes (177) to hold precisely as before, except that in calculating $`\delta I ( \Omega )`$ according to (178), the variation $`\delta \psi^{\alpha}`$ _anticommutes_ with all operators $`\psi^{\alpha}`$ and $`\overline{\psi}^{\beta}`$. In these theories it turns out that the momentum $`\pi_{\alpha}`$ conjugate to $`\psi^{\alpha}`$ is just a linear combination of $`\overline{\psi}`$, because the Lagrangian is only linear in the derivatives of $`\psi`$. With the anticommuting fields the field equations (179) are deduced as before, also the Schrödinger equation (180), the commutation rules being given by (186) and (187). But now in order to make (187) valid, since $`\delta \psi^{\beta}`$ anticommutes with the $`\psi`$ and $`\pi`$ operators,<sup><a id="fnref-21" href="#fn-21">21</a></sup> the canonical commutation law must be written

<a id="eq-196"></a>

```math
\{ \psi^{\alpha} ( r,t ) ,\pi_{\beta} ( r^{\prime} ,t ) \} = - i \hbar \delta_{\alpha \beta} \delta^{3} ( \boldsymbol{r} - \boldsymbol{r}^{\prime} ) \qquad \text{(196)}
```

The general commutation rule (194) is still valid provided that $`\mathcal{Q}`$ and $`\mathcal{R}`$ are also expressions bilinear in the $`\overline{\psi}`$ and $`\psi`$.

The interpretation of the operators, and the justification for the Schwinger principle, in the case of anticommuting fields, is not clear. But it is clear that the Schwinger principle in this case gives a consistent and simple formulation of a relativistic quantum field theory. And we may as well take advantage of the method, even if we do not quite understand its conceptual basis. The resulting theory is mathematically unambiguous, and gives results in agreement with experiment; that should be good enough.

---

## Notes

<a id="fn-16"></a>**16.** These three articles may be found in Schwinger, _Selected Papers on Quantum Electrodynamics_. [↩](#fnref-16)

<a id="fn-17"></a>**17.** Deleted “for”; the original statement read “condition that for its $`\delta I ( \Omega ) = 0`$” [↩](#fnref-17)

<a id="fn-18"></a>**18.** Eq. (185) lacked a label in v.2. The discussion beginning at Eq. (182) and continuing to Eq. (186) is unusually different between the editions. What is here follows Moravcsik’s v.2 with the addition of the phrase “the matrix element” at Eq. (185). [↩](#fnref-18)

<a id="fn-19"></a>**19.** A $`\delta`$ was missing: the equation read $`i \hbar \mathcal{O} = \boldsymbol{[} \delta I ( \Omega ) , \mathcal{O} ( \sigma ) \boldsymbol{]}`$. [↩](#fnref-19)

<a id="fn-20"></a>**20.** The notation originally used for anticommutators was $`AB + BA = [ A,B ]_{+}`$.The more familiar $`\{ A,B \}`$ has been used instead. [↩](#fnref-20)

<a id="fn-21"></a>**21.** Here, $`\psi`$ was substituted for the original $`\phi`$ (the variable in Eq. (187)) for clarity. [↩](#fnref-21)

---

## References

<a id="ref-13"></a>**[13]** R. E. Peierls, “The commutation laws of relativistic field theory”, _Proc. Roy. Soc. A_ **214** (1952) 143. Note the year of publication is 1952. [↩](#refback-13-1)

---

[← Scattering Problems and Born Approximation](03-scattering-problems-and-born-approximation.md) · [Examples of Quantized Field Theories →](05-examples-of-quantized-field-theories.md)
