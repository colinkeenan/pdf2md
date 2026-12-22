<!-- pdf2md:added -->
[← Lecture 4 Notes](07a-lecture-4-notes.md) · [Contents](00-contents.md) · [Lecture 5: transcript](08-lecture-5-complex-scalar-field-theory-and-anti-particle.md) · [Lecture 6 Notes →](09a-lecture-6-notes.md)

---

# Lecture 5 Notes

<sup>Lecture 5 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=wRHJjg9jBjA), the text between them is rewritten from the [transcript](08-lecture-5-complex-scalar-field-theory-and-anti-particle.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-5-feb-21-2023"></a>Lecture 5 (Feb. 21, 2023)

_Conserved charges as quantum generators of symmetries, finite transformations, quantization of a complex scalar field theory, the charge of a complex field, the concept of antiparticle, propagators._

<a id="s-5-1"></a>

## 5.1 Recap: Conserved Charges and Generators of Symmetries

<sup>[▶ 0:11](https://www.youtube.com/watch?v=wRHJjg9jBjA&t=11s)</sup>

Last time, we more or less finished the quantization of the free scalar field theory. We showed that the excitations of that theory give rise to relativistic particles, and we discussed the structure of the Hilbert space, the conserved quantities, and so on. At the end, we began to discuss how to understand a conserved charge at the quantum level ([(4.36)](07a-lecture-4-notes.md#eq-4.36)–[(4.44)](07a-lecture-4-notes.md#eq-4.44)).

**Classically**, a symmetry transformation takes $`\phi_{a}`$ to some $`\phi_{a}'`$, which we normally write in the infinitesimal form

<a id="eq-5.1"></a>

```math
\phi_{a} \to \phi_{a}' = \phi_{a} + \epsilon_{\alpha} f_{a}^{\alpha} ( \phi_{a} , \partial \phi_{a} ) . \qquad \text{(5.1)}
```

There can be several symmetries: $`\alpha`$ labels the different transformations, each with its own parameter $`\epsilon_{\alpha}`$. The transformation $`f_{a}^{\alpha}`$ can depend on $`\phi_{a}`$ and also on its derivatives. Such a symmetry generates a conserved current, one for each $`\alpha`$,

<a id="eq-5.2"></a>

```math
J_{\alpha}^{\mu} , \qquad \partial_{\mu} J_{\alpha}^{\mu} = 0 , \qquad \text{(5.2)}
```

and Noether's theorem tells us how to write the current down explicitly:

<a id="eq-5.3"></a>

```math
J_{\alpha}^{\mu} = \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} f_{a}^{\alpha} - K_{\alpha}^{\mu} , \qquad \text{(5.3)}
```

where $`K_{\alpha}^{\mu}`$ comes from the transformation of the Lagrangian density: we suppose that under [(5.1)](#eq-5.1)

<a id="eq-5.4"></a>

```math
\delta \mathcal{L} = \epsilon_{\alpha} \, \partial_{\mu} K_{\alpha}^{\mu} . \qquad \text{(5.4)}
```

The index $`\alpha`$ only labels the different symmetries; it does not matter whether it is written up or down, and it is put wherever it is convenient. Any repeated index is summed, $`\alpha`$ included (with a single symmetry there is of course no sum). The zeroth component of the current, integrated over all of space, gives a conserved charge,

<a id="eq-5.5"></a>

```math
Q_{\alpha} = \int d^{3} x \; J_{\alpha}^{0} . \qquad \text{(5.5)}
```

**At the quantum level**, the fields become quantum operators, the whole current becomes a quantum operator, and so does $`Q_{\alpha}`$. Because it is conserved, $`Q_{\alpha}`$ is a time-independent operator; we saw this explicitly for the Hamiltonian and the momentum, which do not depend on time. But quantum mechanically $`Q_{\alpha}`$ plays a more important role: it can be viewed as a **generator of symmetries**. We will show that

<a id="eq-5.6"></a>

```math
[ \epsilon_{\alpha} Q_{\alpha} , \phi_{a} ( \vec{x} ) ] = - i \epsilon_{\alpha} f_{a}^{\alpha} ( \vec{x} ) . \qquad \text{(5.6)}
```

The commutator of $`\epsilon_{\alpha} Q_{\alpha}`$ with $`\phi_{a}`$ generates the infinitesimal transformation [(5.1)](#eq-5.1). That is why $`Q_{\alpha}`$ is also called the generator of the symmetry.

<a id="s-5-2"></a>

## 5.2 Proof that the Charges Generate the Transformations

<sup>[▶ 7:00](https://www.youtube.com/watch?v=wRHJjg9jBjA&t=420s)</sup>

The statement [(5.6)](#eq-5.6) is very easy to show in the general case.

<a id="s-5-2-1"></a>

**5.2.1 Transformations without Time Derivatives**

First suppose that $`f_{a}^{\alpha}`$ does not contain $`\partial_{0} \phi_{a}`$, and that $`K_{\alpha}^{0} = 0`$. This more limited case covers the majority of examples:

- $`T^{\mu i}`$, the currents for spatial translations, which you worked out in the problem set. For a spatial translation $`f`$ is given by the spatial derivatives of the field and does not involve a time derivative, and the zeroth component of $`K`$ is zero. Here $`i`$, one for each direction of translation, is the counterpart of $`\alpha`$, and $`\mu`$ is the $`\mu`$ of $`J^{\mu}`$.
- All **internal symmetries**, by which we mean transformations that do not involve the spacetime coordinates. An example is the complex scalar field of [problem set 1](39-problem-set-1.md), which can be rotated by a phase. In contrast, the transformations from which we find the stress tensor are spacetime translations; those are spacetime symmetries. For an internal symmetry the transformation does not contain the time derivative.

In this case the zeroth component of the current is just the first term of [(5.3)](#eq-5.3). Its first factor, $`\partial \mathcal{L} / \partial ( \partial_{\mu} \phi_{a} )`$ at $`\mu = 0`$, is the derivative of $`\mathcal{L}`$ with respect to the time derivative of $`\phi_{a}`$, which is by definition the canonical momentum density conjugate to $`\phi_{a}`$:

<a id="eq-5.7"></a>

```math
J_{\alpha}^{0} = \pi_{a} f_{a}^{\alpha} . \qquad \text{(5.7)}
```

One comment on this expression. Classically it can be written in whatever way one wants. Quantum mechanically there is an important subtlety: $`f_{a}^{\alpha}`$ typically involves $`\phi`$, and $`\pi_{a}`$ is the momentum, and the two do not necessarily commute. This is the field theory version of the **operator ordering ambiguity** that is already present in non-relativistic quantum mechanics: in going from classical to quantum mechanics there is the issue of how to order the operators when $`x`$ and $`p`$ appear at the same time. So here too there is a potential operator ordering ambiguity, to which one has to pay attention. Often such ambiguities can be resolved by physical considerations; we will see an example in a little while ([Section 5.4.3](#s-5-4-3)). For now, imagine that some ordering has been chosen.

We also need the canonical commutation relations. We discussed them for a single scalar field; in general, each field has a non-zero commutator only with its own conjugate momentum,

<a id="eq-5.8"></a>

```math
[ \phi_{a} ( \vec{x} ) , \pi_{b} ( \vec{x}' ) ] = i \delta^{( 3 )} ( \vec{x} - \vec{x}' ) \, \delta_{ab} . \qquad \text{(5.8)}
```

Now we simply write down the definition of the commutator in [(5.6)](#eq-5.6). The indices that are summed in $`Q_{\alpha}`$ are renamed $`b`$, since $`a`$ is taken by the field on the right; everything is evaluated at the same time, say $`t = 0`$, and the $`t`$ is suppressed. Using [(5.8)](#eq-5.8),

<a id="eq-5.9"></a>

```math
\begin{aligned} [ \epsilon_{\alpha} Q_{\alpha} , \phi_{a} ( \vec{x} ) ]_{t = 0} &= \int d^{3} x' \; \epsilon_{\alpha} \left[ \pi_{b} ( \vec{x}' ) f_{b}^{\alpha} ( \vec{x}' ) , \phi_{a} ( \vec{x} ) \right] \\ &= - i \epsilon_{\alpha} f_{a}^{\alpha} ( \vec{x} ) , \end{aligned} \qquad \text{(5.9)}
```

which confirms [(5.6)](#eq-5.6). The idea is very simple: the charge is proportional to the momentum, the momentum is conjugate to the field, and the commutator picks out what multiplies the momentum.

From the questions:

- There is no further term from the commutator of $`f_{b}^{\alpha}`$ with $`\phi_{a}`$, because of our restriction. If $`f`$ contains no time derivative, it contains no momentum, and then it commutes with $`\phi_{a}`$, wherever it stands.

**5.2.2 Time Translation**

<sup>[▶ 17:20](https://www.youtube.com/watch?v=wRHJjg9jBjA&t=1040s)</sup>

The assumption of [Section 5.2.1](#s-5-2-1) is not satisfied for time translations. There the charge density is the Hamiltonian density,

<a id="eq-5.10"></a>

```math
\mathcal{H} = \pi_{a} \, \partial_{t} \phi_{a} - \mathcal{L} , \qquad H = \int d^{3} \vec{x} \; \mathcal{H} . \qquad \text{(5.10)}
```

Compared with [(5.3)](#eq-5.3), $`\partial_{t} \phi_{a}`$ is the $`f`$, and $`\mathcal{L}`$ is the analog of $`K`$: here $`K^{0} = \mathcal{L}`$ is non-zero, and the conserved charge is just $`H`$. Now $`f`$ is itself a time derivative (it is a $`\pi`$), and $`\mathcal{L}`$ may contain time derivatives as well, so the general argument above does not apply and the story is more complicated. But in this case we know trivially that the statement is true, because by definition, for $`H`$ acting on any field,

<a id="eq-5.11"></a>

```math
[ H , \phi_{a} ] = - i \partial_{t} \phi_{a} . \qquad \text{(5.11)}
```

This is just the Heisenberg equation, and $`\partial_{t} \phi_{a}`$ is exactly the transformation of the fields under a time translation. So [(5.6)](#eq-5.6) is satisfied in this special case too. One should now read the Heisenberg equation in this way: $`H`$ is the symmetry generator for time translations, and acting on a field it generates the time translation, which infinitesimally is just a time derivative.

From the questions:

- For the time translation one can also check [(5.11)](#eq-5.11) directly: write down the explicit form of $`H`$ and work the commutator out. One does not have to, since it must be true by self-consistency: when we quantized the theory, we were solving the Heisenberg equation.

<a id="s-5-3"></a>

## 5.3 Finite Transformations

<sup>[▶ 20:15](https://www.youtube.com/watch?v=wRHJjg9jBjA&t=1215s)</sup>

These were infinitesimal transformations. Starting from them, one can also generate **finite** transformations of the fields with $`Q_{\alpha}`$. We exponentiate the charges,

<a id="eq-5.12"></a>

```math
U ( \Lambda_{\alpha} ) = e^{i \Lambda_{\alpha} Q_{\alpha}} , \qquad \text{(5.12)}
```

where $`Q_{\alpha}`$ are the operators, and $`\Lambda_{\alpha}`$ is a collection of finite transformation parameters: just some constant numbers (again $`\alpha`$ is summed). Then

<a id="eq-5.13"></a>

```math
U ( \Lambda_{\alpha} ) \, \phi_{a} \, U^{\dagger} ( \Lambda_{\alpha} ) = \phi_{a}' , \qquad \text{(5.13)}
```

where $`\phi_{a}'`$ is now a finite symmetry transformation of $`\phi_{a}`$. When $`\Lambda_{\alpha} = \epsilon_{\alpha} \to 0`$, we can expand the exponential, and [(5.13)](#eq-5.13) reduces to [(5.6)](#eq-5.6) at the leading nontrivial order.

The reason this is true can be seen without doing any calculation: the finite transformation $`U`$ can be built up from an infinite number of infinitesimal transformations.

**Translations.** You already worked out an example in [problem set 2](41-problem-set-2.md):

<a id="eq-5.14"></a>

```math
e^{i H t - i P_{i} x^{i}} \, \phi ( 0 , 0 ) \, e^{- i H t + i P_{i} x^{i}} = \phi ( t , \vec{x} ) . \qquad \text{(5.14)}
```

Here $`H t - P_{i} x^{i}`$ is our $`\Lambda_{\alpha} Q_{\alpha}`$:

<a id="eq-5.15"></a>

```math
H t - P_{i} x^{i} = \Lambda_{\alpha} Q_{\alpha} , \qquad \alpha = ( 0 , i ) , \qquad \Lambda_{\alpha} = ( t , x^{i} ) , \qquad Q_{\alpha} = ( H , - P_{i} ) . \qquad \text{(5.15)}
```

The index $`\alpha`$ runs over $`0`$ and the directions $`i`$, and $`t`$ and $`x^{i}`$ are now just parameters.

**Lorentz transformations.** In [problem set 2](41-problem-set-2.md) you found the conserved charges of the Lorentz symmetry, $`M^{\mu \nu}`$ with $`\mu , \nu = 0 , \ldots , 3`$. Altogether there are six of them: three rotations and three boosts. The finite transformation therefore has six parameters $`\omega_{\mu \nu}`$,

<a id="eq-5.16"></a>

```math
U_{\Lambda} = e^{i \omega_{\mu \nu} M^{\mu \nu}} , \qquad \omega_{\mu \nu} = - \omega_{\nu \mu} . \qquad \text{(5.16)}
```

Because $`M^{\mu \nu}`$ is antisymmetric, as you worked out in the problem set, the parameters should be antisymmetric too. They are the finite rotation angles and boosts. This operator generates a Lorentz transformation:

<a id="eq-5.17"></a>

```math
U_{\Lambda} \, \phi ( x ) \, U_{\Lambda}^{\dagger} = \phi' ( x ) = \phi ( \Lambda^{- 1} x ) , \qquad \text{(5.17)}
```

where $`\Lambda^{- 1} x`$ is the Lorentz transformation of $`x^{\mu}`$ with the parameters $`\omega_{\mu \nu}`$; the capital $`\Lambda`$ is just the corresponding Lorentz transformation.

> [!NOTE]
> **Note by Claude.** [(5.16)](#eq-5.16) and [(5.17)](#eq-5.17) are as on the board. [Problem set 3](43-problem-set-3.md), equation (4), writes the operator with a factor $`\tfrac{1}{2}`$, $`U_{\Lambda} = e^{\frac{i}{2} \omega_{\mu \nu} M^{\mu \nu}}`$; with it the $`\omega_{\mu \nu}`$ are the parameters of the infinitesimal transformation in [problem set 2](41-problem-set-2.md), equations (12)–(13). It also names the transformation so that $`U_{\Lambda} a_{\vec{k}} U_{\Lambda}^{\dagger} = \sqrt{\omega_{\Lambda \vec{k}} / \omega_{\vec{k}}} \; a_{\Lambda \vec{k}}`$ (its equation (8)). Inserted into [(4.4)](07a-lecture-4-notes.md#eq-4.4), with the invariant measure $`d^{3} \vec{k} / \omega_{\vec{k}}`$, this gives $`U_{\Lambda} \phi ( x ) U_{\Lambda}^{\dagger} = \phi ( \Lambda x )`$, which goes with $`U_{\Lambda} | k \rangle = | \Lambda k \rangle`$ of [(4.29)](07a-lecture-4-notes.md#eq-4.29). So the transformation written $`\Lambda^{- 1}`$ in [(5.17)](#eq-5.17) is the one called $`\Lambda`$ there.

**Phase rotation.** Another example is a complex scalar field. There is a Noether current corresponding to rotating the phase of the field, which is a symmetry, and it gives a charge $`Q`$. One can check explicitly that this charge generates the phase rotation of $`\phi`$:

<a id="eq-5.18"></a>

```math
e^{i \alpha Q} \, \phi ( x ) \, e^{- i \alpha Q} = e^{i \alpha} \phi ( x ) . \qquad \text{(5.18)}
```

This concludes our discussion of the real scalar field.

From the questions:

- That the operators [(5.12)](#eq-5.12) represent the finite transformations (that they respect the group law) was not shown here; the result was stated directly. It is guaranteed, because the finite transformations of the group are themselves built up by composing infinitesimal ones; there is a theory of groups and their algebras behind this. It is exactly the same story as for the angular momentum in quantum mechanics, here generalized to general symmetries.
- Rotations correspond to the conservation of angular momentum: the spatial components $`M^{ij}`$ are the standard angular momentum operators. The components $`M^{0 i}`$ are sometimes called the **boost charges**. There is no very intuitive way to think about what they conserve, and as conserved numbers they are not that useful: they do not give anything additional, and conservation of energy, momentum and angular momentum is normally enough to solve a physical problem, which is why one does not see this object often in special relativity. But in quantum field theory it plays an important role: it is the operator that generates the boosts. If we want to do a boost in the Hilbert space, this is the operator that does it.

<a id="s-5-4"></a>

## 5.4 Complex Scalar Field and Antiparticle

<sup>[▶ 35:25](https://www.youtube.com/watch?v=wRHJjg9jBjA&t=2125s)</sup>

With the complex scalar field we get something new: the concept of an antiparticle.

**5.4.1 The Classical Theory**

Consider the Lagrangian density

<a id="eq-5.19"></a>

```math
\mathcal{L} = - \partial_{\mu} \phi \, \partial^{\mu} \phi^{*} - m^{2} \phi^{*} \phi . \qquad \text{(5.19)}
```

Again we consider only the simplest, quadratic Lagrangian, but now $`\phi`$ is complex. One complex field is the same as two real fields: we can decompose $`\phi`$ into its real part and its imaginary part, and then each term of [(5.19)](#eq-5.19) becomes a sum of two squares, so that the Lagrangian separates into a free real scalar field theory for the real part and one for the imaginary part. We just get two copies of our previous theory.

That sounds trivial. But there is an advantage in writing the theory in the form [(5.19)](#eq-5.19) rather than as two separate identical real scalar field theories, and something conceptually new. In this form the phase symmetry is manifest:

<a id="eq-5.20"></a>

```math
\phi \to e^{i \alpha} \phi . \qquad \text{(5.20)}
```

In terms of the real and imaginary parts this is a rotation between the two, which is not manifest when the theory is written as two real fields.

The equation of motion is the same as before, as it must be for two copies of the previous theory,

<a id="eq-5.21"></a>

```math
\partial^{2} \phi - m^{2} \phi = 0 . \qquad \text{(5.21)}
```

We can treat $`\phi`$ and $`\phi^{*}`$ as two independent fields. The canonical momentum density of each is found by differentiating $`\mathcal{L}`$ with respect to its time derivative, which gives the time derivative of the other:

<a id="eq-5.22"></a>

```math
\pi_{\phi} = \partial_{0} \phi^{*} , \qquad \pi_{\phi^{*}} = \partial_{0} \phi . \qquad \text{(5.22)}
```

Since the equation is the same, the basis of solutions is the same as before:

<a id="eq-5.23"></a>

```math
u_{\vec{k}} ( x ) = e^{- i \omega_{\vec{k}} t + i \vec{k} \cdot \vec{x}} , \qquad u_{\vec{k}}^{*} ( x ) . \qquad \text{(5.23)}
```

The most general solution is almost identical to the one for the real field, with one difference. For the real scalar field the coefficient of $`u_{\vec{k}}^{*}`$ was $`a_{\vec{k}}^{*}`$ (classically), because the field had to be real, so that we always had to add the complex conjugate. Now $`\phi`$ is complex and there is no reality condition, so we can choose another arbitrary constant there. By convention we call it $`b_{\vec{k}}^{*}`$; the star is only part of the name:

<a id="eq-5.24"></a>

```math
\phi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left[ a_{\vec{k}} \, u_{\vec{k}} + b_{\vec{k}}^{*} \, u_{\vec{k}}^{*} \right] , \qquad \text{(5.24)}
```

with $`b_{\vec{k}}`$ independent of $`a_{\vec{k}}`$. There are now two sets of complex numbers. This makes sense: with a complex variable the degrees of freedom are doubled, and so are the integration constants. $`\phi^{*}`$ is obtained by taking the complex conjugate of [(5.24)](#eq-5.24), and the full set of integration constants is $`( a_{\vec{k}} , a_{\vec{k}}^{*} , b_{\vec{k}} , b_{\vec{k}}^{*} )`$.

From the questions:

- A field operator does not have to be Hermitian. Something that is directly observable must be Hermitian, but the field $`\phi`$ itself need not be directly observable; it is just a field, and its two parts can be combined into real variables.
- Likewise $`\pi_{\phi}`$ is not the three-momentum. It is the canonical momentum of the canonical quantization, not the spacetime momentum.
- Here we are still in the classical theory. In the quantum theory the star is replaced by the dagger: the adjoint of the field operator.

**5.4.2 Quantization**

<sup>[▶ 44:35](https://www.youtube.com/watch?v=wRHJjg9jBjA&t=2675s)</sup>

For the quantum theory we do exactly as before: all these equations are promoted to operator equations. Every star becomes a dagger,

<a id="eq-5.25"></a>

```math
\phi ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \left[ a_{\vec{k}} \, u_{\vec{k}} + b_{\vec{k}}^{\dagger} \, u_{\vec{k}}^{*} \right] , \qquad \text{(5.25)}
```

and the integration constants $`( a_{\vec{k}} , a_{\vec{k}}^{\dagger} , b_{\vec{k}} , b_{\vec{k}}^{\dagger} )`$ become constant operators.

We still have to impose the equal-time commutation relations. $`\phi`$ and $`\phi^{\dagger}`$ are considered as independent operators; they are both field variables, so they commute with each other, and each commutes with itself:

<a id="eq-5.26"></a>

```math
\begin{aligned} [ \phi , \phi^{\dagger} ] &= [ \phi , \phi ] = [ \phi^{\dagger} , \phi^{\dagger} ] = [ \pi_{\phi} , \pi_{\phi} ] = \cdots = 0 , \\ [ \phi ( t , \vec{x} ) , \pi_{\phi} ( t , \vec{x}' ) ] &= i \delta^{( 3 )} ( \vec{x} - \vec{x}' ) , \end{aligned} \qquad \text{(5.26)}
```

and similarly for $`[ \phi^{\dagger} , \pi_{\phi^{\dagger}} ]`$. To save effort the arguments are not written in the first line, but all of these are evaluated at the same time and at different spatial locations. The only non-zero commutators are those of a field with its own canonical momentum; everything else is zero.

Inserting [(5.25)](#eq-5.25), one finds the commutation relations of the integration constants:

<a id="eq-5.27"></a>

```math
[ a_{\vec{k}} , a_{\vec{k}'}^{\dagger} ] = ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}' ) , \qquad [ b_{\vec{k}} , b_{\vec{k}'}^{\dagger} ] = ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}' ) , \qquad \text{(5.27)}
```

and all other commutators vanish. Previously we had one infinite family of harmonic oscillators; now we get two families. This part is boring: one can guess essentially everything without doing any calculation.

The Hamiltonian in terms of $`a_{\vec{k}}`$ and $`b_{\vec{k}}`$ is also what one would guess: the harmonic oscillators of the $`a_{\vec{k}}`$ and the harmonic oscillators of the $`b_{\vec{k}}`$,

<a id="eq-5.28"></a>

```math
H = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \, \omega_{\vec{k}} \left( a_{\vec{k}}^{\dagger} a_{\vec{k}} + b_{\vec{k}}^{\dagger} b_{\vec{k}} \right) , \qquad \text{(5.28)}
```

where the zero-point energy is left out, as agreed in [Section 4.4](07a-lecture-4-notes.md#s-4-4). The ground state, the vacuum, is again the state annihilated by both families,

<a id="eq-5.29"></a>

```math
a_{\vec{k}} | 0 \rangle = b_{\vec{k}} | 0 \rangle = 0 , \qquad \text{(5.29)}
```

and the excited states are obtained by acting with the creation operators: $`a_{\vec{k}}^{\dagger} | 0 \rangle`$, $`b_{\vec{k}}^{\dagger} | 0 \rangle`$, and so on.

So now we have **two kinds of particles**, generated by $`a_{\vec{k}}^{\dagger}`$ and $`b_{\vec{k}}^{\dagger}`$ respectively. Both satisfy the same on-shell condition,

<a id="eq-5.30"></a>

```math
p^{2} = - m^{2} , \qquad \text{(5.30)}
```

because they come from the same equation: the two particles have the same mass. They also have the same spin, since both are spin-0 scalar particles; there are no directions. How do we tell them apart?

<a id="s-5-4-3"></a>

**5.4.3 The Charge of the U(1) Symmetry**

<sup>[▶ 51:35](https://www.youtube.com/watch?v=wRHJjg9jBjA&t=3095s)</sup>

Here the symmetry [(5.20)](#eq-5.20) becomes useful. The phase rotation is mathematically a $`U ( 1 )`$ transformation ($`U ( 1 )`$ is the mathematical name of the group of phase rotations), so the symmetry is normally called a **$`U ( 1 )`$ symmetry**.

We tell two particles apart by looking at their quantum numbers. So far the quantum numbers of our two particles look the same: the mass is the same, and both have spin 0. A quantum number must be conserved, since it makes no sense to label a particle by a number that changes with time. But there is one more conserved number, the one that corresponds to the $`U ( 1 )`$ symmetry. By Noether's theorem the symmetry gives a conserved charge, which you should have worked out already. Classically it has the form

<a id="eq-5.31"></a>

```math
Q = i \int d^{3} x \left( \pi_{\phi^{*}} \phi^{*} - \pi_{\phi} \phi \right) . \qquad \text{(5.31)}
```

At the quantum level these become operators, and now there is an operator ordering ambiguity: $`\phi`$ does not commute with its own conjugate momentum, and here $`\phi`$ multiplies its conjugate momentum. If we change the order, we get a delta function, and since the two operators are evaluated at the same $`\vec{x}`$, it is a delta function at zero. So at the quantum level different orderings differ by some infinite constant.

We can fix the ambiguity by requiring that the vacuum has charge zero,

<a id="eq-5.32"></a>

```math
Q | 0 \rangle = 0 . \qquad \text{(5.32)}
```

By definition there is nothing in the lowest energy state; it is the vacuum. This requirement fixes the ordering uniquely, whatever the infinite constant. Inserting the expressions for the fields (the time derivatives in [(5.22)](#eq-5.22) give the $`\pi`$'s), one finds again that all the time dependence cancels, because $`Q`$ is conserved, and one is left with the expression below up to some constant. The condition [(5.32)](#eq-5.32) requires that this constant is zero:

<a id="eq-5.33"></a>

```math
Q = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \left[ a_{\vec{k}}^{\dagger} a_{\vec{k}} - b_{\vec{k}}^{\dagger} b_{\vec{k}} \right] . \qquad \text{(5.33)}
```

Written in this form, $`Q`$ automatically annihilates the vacuum, because each annihilation operator stands to the right of its creation operator. The two terms are the occupation numbers of $`a_{\vec{k}}`$ and of $`b_{\vec{k}}`$; writing an occupation number as $`N`$,

<a id="eq-5.34"></a>

```math
Q = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \left( N_{a_{\vec{k}}} - N_{b_{\vec{k}}} \right) . \qquad \text{(5.34)}
```

> [!NOTE]
> **Note by Claude.** [(5.31)](#eq-5.31) is as on the board, and it is the $`Q`$ of [problem set 3](43-problem-set-3.md), equation (6). It is minus the charge that the general formula [(5.7)](#eq-5.7) gives for $`\phi \to e^{i \alpha} \phi`$, for which $`f_{\phi} = i \phi`$, $`f_{\phi^{*}} = - i \phi^{*}`$ and $`J^{0} = i ( \pi_{\phi} \phi - \pi_{\phi^{*}} \phi^{*} )`$. With the sign of [(5.31)](#eq-5.31) one has $`[ Q , \phi ] = - \phi`$ (from [(5.33)](#eq-5.33) and [(5.25)](#eq-5.25), since $`[ Q , a_{\vec{k}} ] = - a_{\vec{k}}`$ and $`[ Q , b_{\vec{k}}^{\dagger} ] = - b_{\vec{k}}^{\dagger}`$), so that the phase rotation is generated by $`e^{- i \alpha Q}`$: $`e^{- i \alpha Q} \, \phi \, e^{i \alpha Q} = e^{i \alpha} \phi`$. This is how problem set 3 writes it (its equations (5) and (31)). The example [(5.18)](#eq-5.18) holds as written for the charge with the sign of [(5.7)](#eq-5.7).

From the questions:

- How does the condition fix anything? In [(5.31)](#eq-5.31) there is no prescription for whether $`\phi`$ stands to the right or to the left of $`\pi`$. A given ordering leads to [(5.33)](#eq-5.33) plus a constant, in general an infinite one, and the condition [(5.32)](#eq-5.32) says that the ordering must be such that this constant is zero. Only the form with each $`a`$ to the right of its $`a^{\dagger}`$ annihilates the vacuum. (Commuting two operators and keeping the commutator does not change the operator, of course.)
- Does the ordering ambiguity have physical consequences? Most of the time it can be fixed, as here, by a physical requirement, and then one need not worry about it any more. But the ambiguity forces us to look for such a requirement (otherwise, which ordering would we use?), and finding it is itself part of understanding the physics.
- Should we have done the same for the infinite energy of the last lecture, by requiring that the ground state has zero energy? No: there we had no ordering ambiguity. The Hamiltonian density is of the form $`\pi^{2} + ( \nabla \phi )^{2} + \phi^{2}`$, squares of single operators. Whatever one gets is what one gets, and if it is an infinite constant, then it is an infinite constant; there is no freedom.
- Why does $`\phi`$ commute with $`\phi^{\dagger}`$? This has nothing to do with field theory; only the commutator with the delta function in [(5.26)](#eq-5.26) does. It is just quantum mechanics: different degrees of freedom commute with each other, as $`x_{1}`$ commutes with $`x_{2}`$, and $`\phi`$ and $`\phi^{\dagger}`$ are the analogs of $`x_{1}`$ and $`x_{2}`$. They should be viewed as variables of the configuration space, and in quantum mechanics the variables of the configuration space always commute with each other.

**5.4.4 Particle and Antiparticle**

<sup>[▶ 1:03:20](https://www.youtube.com/watch?v=wRHJjg9jBjA&t=3800s)</sup>

The key thing in [(5.33)](#eq-5.33) is the minus sign. Calculating the commutators of $`Q`$ with the creation operators (with the daggers, because these are used to create particles), one finds

<a id="eq-5.35"></a>

```math
[ Q , a_{\vec{k}}^{\dagger} ] = a_{\vec{k}}^{\dagger} , \qquad [ Q , b_{\vec{k}}^{\dagger} ] = - b_{\vec{k}}^{\dagger} . \qquad \text{(5.35)}
```

Define the one-particle states of the two kinds,

<a id="eq-5.36"></a>

```math
| k \rangle = \sqrt{2 \omega_{\vec{k}}} \, a_{\vec{k}}^{\dagger} | 0 \rangle , \qquad | \bar{k} \rangle = \sqrt{2 \omega_{\vec{k}}} \, b_{\vec{k}}^{\dagger} | 0 \rangle . \qquad \text{(5.36)}
```

(A word on the notation: the $`k`$ in the ket is not the magnitude of $`\vec{k}`$. Our convention is to write a four-vector $`x^{\mu}`$ simply as $`x`$ and $`p^{\mu}`$ as $`p`$; the $`k`$ here should be viewed as the four-vector. It is a shorthand.) Both are eigenvectors of $`Q`$, one with eigenvalue $`1`$ and the other with eigenvalue $`- 1`$:

<a id="eq-5.37"></a>

```math
Q | k \rangle = | k \rangle , \qquad Q | \bar{k} \rangle = - | \bar{k} \rangle . \qquad \text{(5.37)}
```

So $`| k \rangle`$ and $`| \bar{k} \rangle`$ have the same mass, the same spin 0, but **opposite charge**. Using $`Q`$ we can now distinguish the two particles. Two particles all of whose quantum numbers are the same, except that they have opposite charge, are called **particle** and **antiparticle**: we say that $`a_{\vec{k}}^{\dagger}`$ creates a particle and $`b_{\vec{k}}^{\dagger}`$ creates an antiparticle.

A remark, without proof: in any relativistic quantum field theory, any particle has an antiparticle. In the real scalar field theory we had only one particle; in that case the particle is its own antiparticle.

From the questions:

- Is the conservation of $`Q`$ a non-trivial statement, given that the number of $`a`$ particles and the number of $`b`$ particles are conserved separately? In the free theory they are, and $`Q`$ could have been written down from the beginning. But in general the two numbers are not separately conserved: in a slightly more complicated theory, where the particles are allowed to interact, a particle and an antiparticle can annihilate and disappear. The formalism still works and the symmetry is still there. That is why the symmetry is powerful: it also applies with interactions.
- What is conserved is the difference between the number of particles and the number of antiparticles. Particle and antiparticle have essentially identical properties, except that their charges are opposite, just as in the real world we have matter and antimatter: if the world were made of antimatter, everything would behave the same, only the charges would be different.
- This charge is not necessarily the electric charge, and nothing here involves electromagnetism or repulsion; it can be some other kind of charge, and is the analog of the electric one. For electrons a more complicated formalism is needed, since the particles have spin; there too we will have the electron and the anti-electron, and the story is parallel.
- How can something physical be conserved because of a symmetry that is not a translation in space or in time? That is why it is called an internal symmetry: for things about which we have no good intuition we invent a new name, and once we are used to the name, we say that we understand it. It is indeed not intuitive at first sight, since it is not something from our normal experience. But at the fundamental level it is not that different from energy conservation: a symmetry that leads to a conserved quantity.
- A particle can carry several charges. Whatever charges there are, those of the particle and of the antiparticle are always opposite.

<a id="s-5-5"></a>

## 5.5 Propagators

<sup>[▶ 1:12:15](https://www.youtube.com/watch?v=wRHJjg9jBjA&t=4335s)</sup>

This concludes our discussion of the complex field. In the few minutes that are left we begin the next topic, the concept of the propagator.

Recall non-relativistic quantum mechanics. There the position eigenvector $`| \vec{x} \rangle`$, the eigenvector of the position operator $`\hat{\vec{x}}`$ (with a hat, to emphasize that it is the operator), plays a key role, because we use it to define the wave function,

<a id="eq-5.38"></a>

```math
\langle \vec{x} | \psi \rangle = \psi ( \vec{x} ) , \qquad | \psi ( \vec{x} ) |^{2} , \qquad \text{(5.38)}
```

whose amplitude squared gives the probability of the particle being at the location $`\vec{x}`$. Normally we use the language of the Schrödinger picture: we start with the wave function at some time $`t'`$ and want to find it at some time $`t`$,

<a id="eq-5.39"></a>

```math
\psi ( \vec{x} , t' ) \ \text{at} \ t' \quad \longrightarrow \quad \psi ( \vec{x} , t ) . \qquad \text{(5.39)}
```

This is the question of quantum mechanics: knowing the wave function at the initial time, find the wave function at some future time.

Now consider the same question in the **Heisenberg picture**. In the Schrödinger picture there is just one set of eigenvectors of $`\hat{\vec{x}}`$, for the different eigenvalues. In the Heisenberg picture the position operator depends on time, $`\hat{\vec{x}} ( t )`$, and the position operators at different times are different. A position eigenvector therefore needs a label $`t`$:

<a id="eq-5.40"></a>

```math
\hat{\vec{x}} ( t ) \, | \vec{x} , t \rangle = \vec{x} \, | \vec{x} , t \rangle . \qquad \text{(5.40)}
```

The $`t`$ does not mean that this vector evolves with time. It is a label: it says that this is the eigenvector of the position operator at time $`t`$.

In this language the question of quantum mechanics is reformulated as follows: what is the value of the object

<a id="eq-5.41"></a>

```math
\langle \vec{x} , t | \vec{x}' , t' \rangle \equiv G ( \vec{x} , t ; \vec{x}' , t' ) \, ? \qquad \text{(5.41)}
```

Suppose we are in the position eigenstate at time $`t'`$ with the value $`\vec{x}'`$: what is the amplitude to go to the location $`\vec{x}`$ at time $`t`$? Remember that this object does not involve a time evolution; the two vectors are simply eigenvectors of the position operators at two different times. The object $`G`$ is called the **propagator**.

If we know the propagator of a quantum system, we have full knowledge of that system; we have already solved it. Why? Suppose we want to find the wave function at time $`t`$. In the Heisenberg picture it is by definition the overlap of $`| \psi \rangle`$ with the position eigenvector at time $`t`$. Inserting a complete set of states (the identity), we find

<a id="eq-5.42"></a>

```math
\begin{aligned} \psi ( t , \vec{x} ) = \langle \vec{x} , t | \psi \rangle &= \int d^{3} \vec{x}' \; \langle \vec{x} , t | \vec{x}' , t' \rangle \langle \vec{x}' , t' | \psi \rangle \\ &= \int d^{3} \vec{x}' \; G ( \vec{x} , t ; \vec{x}' , t' ) \, \psi ( t' , \vec{x}' ) . \end{aligned} \qquad \text{(5.42)}
```

The last factor is the wave function at $`t'`$. So, given the initial wave function, if we know the propagator we only need to do an integral to find the wave function at the later time. The full knowledge of the quantum mechanical system is encoded in the propagator.

We now want the analog of this object in relativistic quantum field theory. How do we define a propagator there, and what is the analog of the position eigenstate? We discuss this next time.

---

[← Lecture 4 Notes](07a-lecture-4-notes.md) · [Contents](00-contents.md) · [Lecture 5: transcript](08-lecture-5-complex-scalar-field-theory-and-anti-particle.md) · [Lecture 6 Notes →](09a-lecture-6-notes.md)
